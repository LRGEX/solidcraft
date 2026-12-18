//! Desktop cloud-observer coverage at level B (the app with fakes), signed out and with no
//! `DocumentWatch` subscriber.

use super::{Cloud, Origin, Recorder};
use crate::control::DocumentWatch;
use crate::scenario::Harness;
use serde_json::json;

static UNSUBSCRIBED: DocumentWatch = DocumentWatch::new();

fn harness_with_recorder() -> (Harness, Recorder) {
    let mut h = Harness::new();
    h.app.design_watch = &UNSUBSCRIBED;
    h.app.home.open = false;
    let recorder = Recorder::new();
    h.app.cloud = Cloud::with_observer(Box::new(recorder.clone()));
    (h, recorder)
}

fn same_file(path: Option<&str>, expected: &std::path::Path) -> bool {
    path.is_some_and(|path| crate::documents::same_path(path, &expected.to_string_lossy()))
}

/// REGRESSION: M04_CLOUD_SAVE
#[test]
fn unsubscribed_save_reaches_cloud_observer_once() {
    let (mut h, recorder) = harness_with_recorder();
    h.app.run("solid.box", json!({"length": 10, "width": 10, "height": 10})).unwrap();
    let path = h.dir.join("CloudActive.sc");
    assert!(crate::save_job::start(&mut h.app, "file.save_as", json!({"path": path.to_string_lossy()})));
    h.frame();
    h.settle();
    assert!(!UNSUBSCRIBED.subscribed(), "no control subscriber is listening");
    let events = recorder.saved();
    assert_eq!(events.len(), 1, "{events:?}");
    let event = &events[0];
    assert_eq!(event.document_id, h.app.session.document_id);
    assert!(same_file(event.path.as_deref(), &path), "{event:?}");
    assert!(event.previous_path.is_none(), "{event:?}");
    assert!(event.disk.is_some(), "{event:?}");
    assert_eq!(event.origin, Origin::Active);
    assert!(!h.app.session.is_dirty());
    assert!(path.exists());
}

/// REGRESSION: M04_CLOUD_BG_SAVE
#[test]
fn unsubscribed_background_control_save_notifies_cloud_observer_once() {
    let mut h = Harness::new();
    h.app.design_watch = &UNSUBSCRIBED;
    h.app.home.open = false;
    h.app.run("solid.box", json!({"length": 10, "width": 10, "height": 10})).unwrap();
    let path_a = h.dir.join("CloudBgA.sc");
    h.app.run("file.save_as", json!({"path": path_a.to_string_lossy()})).unwrap();
    crate::documents::new_tab(&mut h.app);
    h.app.run("solid.box", json!({"length": 20, "width": 10, "height": 5})).unwrap();
    let path_b = h.dir.join("CloudBgB.sc");
    h.app.run("file.save_as", json!({"path": path_b.to_string_lossy()})).unwrap();
    let document_b = h.app.session.document_id.clone();
    h.app.run("solid.sphere", json!({"diameter": 4})).unwrap();
    crate::documents::switch(&mut h.app, 0);

    let recorder = Recorder::new();
    h.app.cloud = Cloud::with_observer(Box::new(recorder.clone()));
    let (reply, _) = h.call_queued(
        "engine.execute",
        json!({"document": document_b, "command": "file.save", "params": {}}),
    );
    assert_eq!(reply["ok"], true, "{reply}");
    assert!(!UNSUBSCRIBED.subscribed(), "no control subscriber is listening");
    let events = recorder.saved();
    assert_eq!(events.len(), 1, "{events:?}");
    let event = &events[0];
    assert_eq!(event.document_id, document_b);
    assert!(same_file(event.path.as_deref(), &path_b), "{event:?}");
    assert_eq!(event.origin, Origin::Background);
    let owner_b = crate::documents::open_sessions(&h.app).into_iter().find(|s| s.document_id == document_b).unwrap();
    assert!(!owner_b.is_dirty(), "the background save landed");

    // A failing background control save notifies nobody and leaves the design dirty.
    crate::documents::switch(&mut h.app, 1);
    h.app.run("solid.sphere", json!({"diameter": 3})).unwrap();
    crate::documents::switch(&mut h.app, 0);
    let bad = h.dir.join("missing-cloud-dir").join("CloudBgB.sc");
    let (reply, _) = h.call_queued(
        "engine.execute",
        json!({"document": document_b, "command": "file.save", "params": {"path": bad.to_string_lossy()}}),
    );
    assert_eq!(reply["ok"], false, "{reply}");
    assert_eq!(recorder.saved().len(), 1, "no notification for a failed save");
    let owner_b = crate::documents::open_sessions(&h.app).into_iter().find(|s| s.document_id == document_b).unwrap();
    assert!(owner_b.is_dirty(), "the failed save kept the changes to save");
    assert!(same_file(owner_b.path.as_deref(), &path_b), "the failed save kept the original path");
}

#[test]
fn programmatic_save_notifies_cloud_observer_once_and_failure_none() {
    let (mut h, recorder) = harness_with_recorder();
    h.app.run("solid.box", json!({"length": 10, "width": 10, "height": 10})).unwrap();
    let path = h.dir.join("CloudProgrammatic.sc");
    let saved = h.app.run("file.save_as", json!({"path": path.to_string_lossy()}));
    assert!(saved.is_ok(), "{saved:?}");
    let events = recorder.saved();
    assert_eq!(events.len(), 1, "{events:?}");
    assert_eq!(events[0].origin, Origin::Programmatic);
    assert_eq!(events[0].document_id, h.app.session.document_id);
    assert!(same_file(events[0].path.as_deref(), &path));

    h.app.run("solid.sphere", json!({"diameter": 4})).unwrap();
    let bad = h.dir.join("missing-prog-dir").join("CloudProgrammatic.sc");
    assert!(h.app.run("file.save_as", json!({"path": bad.to_string_lossy()})).is_err());
    assert_eq!(recorder.saved().len(), 1, "a failed programmatic save notifies nobody");
    assert!(h.app.session.is_dirty());
    assert!(same_file(h.app.session.path.as_deref(), &path));
}

#[test]
fn failed_active_save_notifies_no_cloud_observer_and_keeps_dirty() {
    let (mut h, recorder) = harness_with_recorder();
    h.app.run("solid.box", json!({"length": 10, "width": 10, "height": 10})).unwrap();
    let bad = h.dir.join("missing-active-dir").join("CloudFailed.sc");
    assert!(crate::save_job::start(&mut h.app, "file.save_as", json!({"path": bad.to_string_lossy()})));
    h.frame();
    h.settle();
    assert!(recorder.saved().is_empty(), "{:?}", recorder.saved());
    assert!(h.app.session.is_dirty());
    assert!(h.app.session.path.is_none());
    assert!(!bad.exists());
}

#[test]
fn asynchronous_save_all_notifies_cloud_observer_once_per_saved_tab() {
    let mut h = Harness::new();
    h.app.design_watch = &UNSUBSCRIBED;
    h.app.home.open = false;
    let path_a = h.dir.join("CloudAllAsyncA.sc");
    h.app.run("solid.box", json!({"length": 10, "width": 10, "height": 10})).unwrap();
    h.app.run("file.save_as", json!({"path": path_a.to_string_lossy()})).unwrap();
    let doc_a = h.app.session.document_id.clone();
    h.app.run("solid.sphere", json!({"diameter": 4})).unwrap();
    crate::documents::new_tab(&mut h.app);
    let path_b = h.dir.join("CloudAllAsyncB.sc");
    h.app.run("solid.box", json!({"length": 20, "width": 10, "height": 5})).unwrap();
    h.app.run("file.save_as", json!({"path": path_b.to_string_lossy()})).unwrap();
    let doc_b = h.app.session.document_id.clone();
    h.app.run("solid.sphere", json!({"diameter": 6})).unwrap();
    crate::documents::new_tab(&mut h.app);
    h.app.run("solid.box", json!({"length": 5, "width": 5, "height": 5})).unwrap();
    crate::documents::switch(&mut h.app, 0);
    let recorder = Recorder::new();
    h.app.cloud = Cloud::with_observer(Box::new(recorder.clone()));

    assert!(crate::save_job::start_all(&mut h.app));
    crate::save_job::tick(&mut h.app, true);
    let events = recorder.saved();
    assert_eq!(events.len(), 2, "{events:?}");
    let a = events.iter().find(|event| event.document_id == doc_a).unwrap();
    let b = events.iter().find(|event| event.document_id == doc_b).unwrap();
    assert_eq!(a.origin, Origin::Active);
    assert_eq!(b.origin, Origin::Background);
    assert!(same_file(a.path.as_deref(), &path_a));
    assert!(same_file(b.path.as_deref(), &path_b));
    for session in crate::documents::open_sessions(&h.app) {
        if session.path.is_none() {
            assert!(session.is_dirty(), "the untitled tab was skipped");
        } else {
            assert!(!session.is_dirty(), "saved tab {:?} is clean", session.path);
        }
    }
}

#[test]
fn synchronous_save_all_notifies_cloud_observer_once_per_saved_tab() {
    let mut h = Harness::new();
    h.app.design_watch = &UNSUBSCRIBED;
    h.app.home.open = false;
    let path_a = h.dir.join("CloudAllSyncA.sc");
    h.app.run("solid.box", json!({"length": 10, "width": 10, "height": 10})).unwrap();
    h.app.run("file.save_as", json!({"path": path_a.to_string_lossy()})).unwrap();
    let doc_a = h.app.session.document_id.clone();
    h.app.run("solid.sphere", json!({"diameter": 4})).unwrap();
    crate::documents::new_tab(&mut h.app);
    let path_b = h.dir.join("CloudAllSyncB.sc");
    h.app.run("solid.box", json!({"length": 20, "width": 10, "height": 5})).unwrap();
    h.app.run("file.save_as", json!({"path": path_b.to_string_lossy()})).unwrap();
    let doc_b = h.app.session.document_id.clone();
    h.app.run("solid.sphere", json!({"diameter": 6})).unwrap();
    crate::documents::new_tab(&mut h.app);
    h.app.run("solid.box", json!({"length": 5, "width": 5, "height": 5})).unwrap();
    crate::documents::switch(&mut h.app, 0);
    let recorder = Recorder::new();
    h.app.cloud = Cloud::with_observer(Box::new(recorder.clone()));

    let reply = h.app.run("file.save_all", json!({})).unwrap();
    assert_eq!(reply["saved_count"], 2, "{reply}");
    assert_eq!(reply["skipped_count"], 1, "{reply}");
    let events = recorder.saved();
    assert_eq!(events.len(), 2, "{events:?}");
    let a = events.iter().find(|event| event.document_id == doc_a).unwrap();
    let b = events.iter().find(|event| event.document_id == doc_b).unwrap();
    assert_eq!(a.origin, Origin::Active);
    assert_eq!(b.origin, Origin::Background);
    assert!(same_file(a.path.as_deref(), &path_a));
    assert!(same_file(b.path.as_deref(), &path_b));
}

fn linked_assembly(h: &mut Harness, linked_bodies: bool) -> (std::path::PathBuf, std::path::PathBuf) {
    let part = h.dir.join("cloud_bracket.scprt");
    let mut p = solidcraft_engine_app::session();
    p.execute("solid.box", &json!({"length": 10, "width": 10, "height": 10, "body_name": "Bracket"})).unwrap();
    p.execute("file.save_as", &json!({"path": part})).unwrap();
    let assembly = h.dir.join("cloud_frame.scasm");
    let mut a = solidcraft_engine_app::session();
    a.execute("file.save_as", &json!({"path": assembly})).unwrap();
    a.execute("component.insert_design", &json!({"path": part})).unwrap();
    a.execute("file.save", &json!({"linked_bodies": linked_bodies})).unwrap();
    (part, assembly)
}

#[test]
fn linked_open_notifies_cloud_observer_once() {
    let (mut h, recorder) = harness_with_recorder();
    let (_part, assembly) = linked_assembly(&mut h, true);
    h.app.open_chosen_file(&assembly.to_string_lossy());
    h.settle();
    let events = recorder.opened();
    assert_eq!(events.len(), 1, "{events:?}");
    let event = &events[0];
    assert_eq!(event.document_id, h.app.session.document_id);
    assert!(crate::documents::same_path(&event.path, &assembly.to_string_lossy()));
    assert!(!event.read_only);
    assert!(event.warnings.is_empty(), "{event:?}");
    assert!(event.link_warning.is_none(), "{event:?}");
    assert_eq!(event.origin, Origin::Active);
}

#[test]
fn missing_link_open_notifies_cloud_observer_with_warning() {
    let (mut h, recorder) = harness_with_recorder();
    let (part, assembly) = linked_assembly(&mut h, false);
    std::fs::remove_file(&part).unwrap();
    h.app.open_chosen_file(&assembly.to_string_lossy());
    h.settle();
    let events = recorder.opened();
    assert_eq!(events.len(), 1, "{events:?}");
    let event = &events[0];
    assert_eq!(event.document_id, h.app.session.document_id);
    assert!(crate::documents::same_path(&event.path, &assembly.to_string_lossy()));
    assert!(event.link_warning.is_some() || !event.warnings.is_empty(), "{event:?}");
    assert!(!h.app.session.is_dirty(), "an opened design with a missing link starts clean");
}

#[test]
fn failed_open_notifies_no_cloud_observer() {
    let (mut h, recorder) = harness_with_recorder();
    let broken = h.dir.join("broken_cloud.sc");
    std::fs::write(&broken, b"not a design").unwrap();
    h.app.open_chosen_file(&broken.to_string_lossy());
    h.settle();
    assert!(recorder.opened().is_empty(), "{:?}", recorder.opened());
    assert!(h.app.status.as_ref().is_some_and(|(_, _, error)| *error), "{:?}", h.app.status);
    let missing = h.dir.join("missing_cloud.sc");
    assert!(h.app.run("doc.open", json!({"path": missing.to_string_lossy()})).is_err());
    assert!(recorder.opened().is_empty());
}

#[test]
fn programmatic_open_and_insert_notify_cloud_observer_correctly() {
    let (mut h, recorder) = harness_with_recorder();
    let (_part, assembly) = linked_assembly(&mut h, true);
    h.app.open_chosen_file(&assembly.to_string_lossy());
    h.settle();
    recorder.clear();
    let other = h.dir.join("cloud_other.sc");
    let mut s = solidcraft_engine_app::session();
    s.execute("solid.box", &json!({"length": 4, "width": 4, "height": 4})).unwrap();
    s.execute("file.save_as", &json!({"path": other})).unwrap();
    let reply = h.app.run("doc.open", json!({"path": other.to_string_lossy()}));
    assert!(reply.is_ok(), "{reply:?}");
    let opened = recorder.opened();
    assert_eq!(opened.len(), 1, "{opened:?}");
    assert_eq!(opened[0].origin, Origin::Programmatic);
    assert_eq!(opened[0].document_id, h.app.session.document_id);
    assert!(crate::documents::same_path(&opened[0].path, &other.to_string_lossy()));

    // Inserting a design into the active one is not an open landing.
    h.app.insert_path_async(&other.to_string_lossy());
    h.settle();
    assert_eq!(recorder.opened().len(), 1, "an insert lands no open event");
}

#[test]
fn observer_failure_leaves_local_save_and_open_unchanged() {
    let (mut h, recorder) = harness_with_recorder();
    recorder.fail();
    h.app.run("solid.box", json!({"length": 10, "width": 10, "height": 10})).unwrap();
    let path = h.dir.join("CloudObserverErr.sc");
    let saved = h.app.run("file.save_as", json!({"path": path.to_string_lossy()}));
    assert!(saved.is_ok(), "{saved:?}");
    assert!(path.exists());
    assert!(!h.app.session.is_dirty());
    assert_eq!(recorder.saved().len(), 1, "the observer was called despite failing");
    assert!(h.app.status.as_ref().is_none_or(|(_, _, error)| !error), "{:?}", h.app.status);

    let other = h.dir.join("CloudObserverErrOpen.sc");
    let mut s = solidcraft_engine_app::session();
    s.execute("solid.box", &json!({"length": 5, "width": 5, "height": 5})).unwrap();
    s.execute("file.save_as", &json!({"path": other})).unwrap();
    h.app.open_chosen_file(&other.to_string_lossy());
    h.settle();
    assert!(crate::documents::same_path(h.app.session.path.as_deref().unwrap_or_default(), &other.to_string_lossy()));
    assert_eq!(recorder.opened().len(), 1, "the observer was called despite failing");
    assert!(h.app.status.as_ref().is_none_or(|(_, _, error)| !error), "{:?}", h.app.status);
}
