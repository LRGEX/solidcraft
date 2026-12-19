//! Permanent, always-installed desktop cloud integration boundary.
//!
//! Local saving and opening stay independent of the cloud: an observer receives one event at
//! successful save adoption and one at successful open landing, even when no control client is
//! subscribed. Dispatch only queues the event for a background worker; an observer error or panic
//! is ignored so it never changes the local save or open result.

use serde_json::Value;

use crate::SolveApp;

/// Which local path produced an observed save or open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Origin {
    Active,
    Background,
    Programmatic,
}

/// A saved file's size and modification time, provider-neutral.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct DiskStamp {
    pub(crate) len: u64,
    pub(crate) modified_ns: Option<u128>,
}

/// One successful design save.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SavedDesign {
    pub(crate) document_id: String,
    pub(crate) path: Option<String>,
    pub(crate) previous_path: Option<String>,
    pub(crate) disk: Option<DiskStamp>,
    pub(crate) origin: Origin,
}

/// One successful open landing (including an importer plugin's open).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct OpenedDesign {
    pub(crate) document_id: String,
    pub(crate) path: String,
    pub(crate) read_only: bool,
    pub(crate) warnings: Vec<String>,
    pub(crate) link_warning: Option<String>,
    pub(crate) origin: Origin,
}

impl OpenedDesign {
    /// Build the event from the `doc.open` / `file.import` reply and the landed session.
    pub(crate) fn from_reply(document_id: String, path: &str, read_only: bool, reply: &Value, origin: Origin) -> Self {
        let reply_read_only = reply.get("read_only").and_then(Value::as_bool).unwrap_or(false);
        let warnings = reply
            .get("warnings")
            .and_then(Value::as_array)
            .map(|items| items.iter().filter_map(Value::as_str).map(str::to_owned).collect())
            .unwrap_or_default();
        let link_warning = reply.get("link_warning").and_then(Value::as_str).map(str::to_owned);
        Self { document_id, path: path.to_owned(), read_only: read_only || reply_read_only, warnings, link_warning, origin }
    }
}

/// Receives one event per local success; implementations must not do I/O here.
pub(crate) trait Observer {
    fn design_saved(&self, event: &SavedDesign) -> Result<(), String>;
    fn design_opened(&self, event: &OpenedDesign) -> Result<(), String>;
}

/// The app's cloud integration: the observer is installed unconditionally on every `SolveApp`.
pub(crate) struct Cloud {
    observer: Box<dyn Observer>,
}

impl Cloud {
    /// Install the signed-out OneDrive boundary behind a non-blocking queue.
    pub(crate) fn installed() -> Self {
        Self { observer: Box::new(SignedOutQueue::new()) }
    }

    /// Install an observer supplied by a test.
    #[cfg(test)]
    pub(crate) fn with_observer(observer: Box<dyn Observer>) -> Self {
        Self { observer }
    }

    /// Dispatch a successful save; observer failures never reach the caller.
    pub(crate) fn saved(&self, event: SavedDesign) {
        let observer = &self.observer;
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| observer.design_saved(&event)));
    }

    /// Dispatch a successful open landing; observer failures never reach the caller.
    pub(crate) fn opened(&self, event: OpenedDesign) {
        let observer = &self.observer;
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| observer.design_opened(&event)));
    }
}

/// Convert an engine file stamp for the desktop observer payload.
pub(crate) fn disk_stamp(stamp: Option<solidcraft_engine::io::design_lock::FileStamp>) -> Option<DiskStamp> {
    stamp.map(|stamp| DiskStamp { len: stamp.len, modified_ns: stamp.modified_ns })
}

#[derive(Clone)]
enum QueuedEvent {
    Saved(SavedDesign),
    Opened(OpenedDesign),
}

/// The signed-out OneDrive observer: copies events off the window thread to a named worker.
struct SignedOutQueue {
    #[cfg(not(target_arch = "wasm32"))]
    tx: Option<std::sync::mpsc::Sender<QueuedEvent>>,
}

impl SignedOutQueue {
    fn new() -> Self {
        Self {
            #[cfg(not(target_arch = "wasm32"))]
            tx: worker_sender().clone(),
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn enqueue(&self, event: QueuedEvent) -> Result<(), String> {
        match &self.tx {
            Some(tx) => tx.send(event).map_err(|_| "the cloud observer queue closed".to_owned()),
            None => Err("the cloud observer worker did not start".to_owned()),
        }
    }

    #[cfg(target_arch = "wasm32")]
    fn enqueue(&self, _event: QueuedEvent) -> Result<(), String> {
        // No background thread in the browser M0 build: signed out, so there is no I/O to queue.
        let _ = solidcraft_cloud::onedrive::OneDrive::signed_out();
        Ok(())
    }
}

impl Observer for SignedOutQueue {
    fn design_saved(&self, event: &SavedDesign) -> Result<(), String> {
        self.enqueue(QueuedEvent::Saved(event.clone()))
    }

    fn design_opened(&self, event: &OpenedDesign) -> Result<(), String> {
        self.enqueue(QueuedEvent::Opened(event.clone()))
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn worker_sender() -> &'static Option<std::sync::mpsc::Sender<QueuedEvent>> {
    static QUEUE: std::sync::OnceLock<Option<std::sync::mpsc::Sender<QueuedEvent>>> = std::sync::OnceLock::new();
    QUEUE.get_or_init(|| {
        let (tx, rx) = std::sync::mpsc::channel::<QueuedEvent>();
        let spawned = std::thread::Builder::new().name("cloud-observer".into()).spawn(move || {
            // The permanent signed-out provider. M0-04 only takes events off the window thread;
            // M1 authenticates and consumes them through the provider-neutral interface.
            let provider = solidcraft_cloud::onedrive::OneDrive::signed_out();
            for event in rx {
                let document_id = match &event {
                    QueuedEvent::Saved(saved) => saved.document_id.as_str(),
                    QueuedEvent::Opened(opened) => opened.document_id.as_str(),
                };
                let _ = (document_id, solidcraft_cloud::StorageProvider::session(&provider));
            }
        });
        spawned.ok().map(|_| tx)
    })
}

/// Record successful saves and opens in a test without any cloud I/O.
#[cfg(test)]
#[derive(Clone, Default)]
pub(crate) struct Recorder {
    events: std::sync::Arc<std::sync::Mutex<Vec<RecordedEvent>>>,
    fail: std::sync::Arc<std::sync::atomic::AtomicBool>,
}

#[cfg(test)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum RecordedEvent {
    Saved(SavedDesign),
    Opened(OpenedDesign),
}

#[cfg(test)]
impl Recorder {
    pub(crate) fn new() -> Self {
        Self::default()
    }

    /// Make the next observer calls report an error after recording the attempt.
    pub(crate) fn fail(&self) {
        self.fail.store(true, std::sync::atomic::Ordering::Relaxed);
    }

    pub(crate) fn events(&self) -> Vec<RecordedEvent> {
        self.events.lock().map(|events| events.clone()).unwrap_or_default()
    }

    pub(crate) fn clear(&self) {
        if let Ok(mut events) = self.events.lock() {
            events.clear();
        }
    }

    pub(crate) fn saved(&self) -> Vec<SavedDesign> {
        self.events()
            .into_iter()
            .filter_map(|event| match event {
                RecordedEvent::Saved(event) => Some(event),
                RecordedEvent::Opened(_) => None,
            })
            .collect()
    }

    pub(crate) fn opened(&self) -> Vec<OpenedDesign> {
        self.events()
            .into_iter()
            .filter_map(|event| match event {
                RecordedEvent::Saved(_) => None,
                RecordedEvent::Opened(event) => Some(event),
            })
            .collect()
    }

    fn record(&self, event: RecordedEvent) -> Result<(), String> {
        if let Ok(mut events) = self.events.lock() {
            events.push(event);
        }
        if self.fail.load(std::sync::atomic::Ordering::Relaxed) { Err("the cloud observer failed".to_owned()) } else { Ok(()) }
    }
}

#[cfg(test)]
impl Observer for Recorder {
    fn design_saved(&self, event: &SavedDesign) -> Result<(), String> {
        self.record(RecordedEvent::Saved(event.clone()))
    }

    fn design_opened(&self, event: &OpenedDesign) -> Result<(), String> {
        self.record(RecordedEvent::Opened(event.clone()))
    }
}

/// Convenience entry used by the save/open completion paths.
pub(crate) fn saved(app: &SolveApp, event: SavedDesign) {
    app.cloud.saved(event);
}

/// Convenience entry used by the open landing paths.
pub(crate) fn opened(app: &SolveApp, event: OpenedDesign) {
    app.cloud.opened(event);
}

#[cfg(test)]
mod tests;
