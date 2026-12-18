ITEM / TIER
M0-04 — Add permanent desktop cloud integration boundaries and isolate OneDrive behind a Rust interface · Tier 2 · KIND code · NEW-CODE true

SYMPTOM
Not reproduced as a runtime regression: the deliverable is absent (NEW-CODE). MEASURED at HEAD `ce02c512a53ba0f76cccadd25424d02105ac5e9d`:
- `ls crates | grep -i cloud` → no output, exit 1; `grep -n "solidcraft-cloud" Cargo.toml Cargo.lock` → no hits; `grep -rn "mod cloud" crates/ui-egui/src` → no hits (only unrelated `point_cloud*`).
- No provider-independent boundary, capability type, observer or fake exists anywhere in `crates/`/`apps/`. Save/open completion only emits subscriber-gated `design.saved`/`design.opened` control events (`crates/ui-egui/src/control.rs:158-161`, `:2609`).

ROOT CAUSE
MEASURED: the only save/open completion hooks are `DocumentWatch` posts that return before doing anything when unsubscribed:
- `crates/ui-egui/src/control.rs:158-161` `let watch = app.design_watch; if !watch.subscribed() { return; }` inside `post_design_saved_for` (`:151`); `post_design_saved` (`:144`) delegates to it.
- `crates/ui-egui/src/control.rs:2609` `if watch.subscribed() && !events.is_empty()` gates `post_background_saved` (`:2607`).
All successful save paths funnel through those two helpers: `lib.rs:2486` (programmatic), `save_job.rs:332` (control active), `:374` (closed-tab off-screen, after the tab-present branch returns at `:366`), `:539` (worker active), `:739` (via `adopt_saved_metadata`, reached from `:360`, async Save All `:753` and async `start_all` `:888`), `:1008` (synchronous `run_save_all`; it does not call `adopt_saved_metadata`), and `control_job.rs:2286` → `post_background_saved` (background control tabs). Failure/refusal/cancel/disk-prompt branches never call these helpers (measured by reading the `Ok`/`Err` matches at `save_job.rs:327-380,531-565,748-760,882-892` and `lib.rs:2484`).
Open landing calls `documents::design_opened` at `file_load.rs:2828` (background), `file_load.rs:3185` (shown) and `lib.rs:3156` (programmatic `doc.open`), all only after `Kind::Open` success; failed opens never reach them (MEASURED by source trace; not executed, RL8).
HYPOTHESIS: none of these hooks would be affected by adding a provider-neutral observer before the `watch.subscribed()` checks; event ordering/content of `DocumentWatch` stays unchanged.

INVESTIGATOR AGREEMENT
single investigator

PLAN + TEST RADIUS
- New crate `crates/cloud` (`solidcraft-cloud`, `[lints] workspace = true`, no workspace deps): provider-neutral IDs, `Capabilities`, a provider trait, a test fake, and an `onedrive` module implementing the trait signed-out (no network/vault/login/UI/feature switch). Add `solidcraft-cloud` to root `workspace.dependencies` and register it in `xtask/src/layers.rs` `TABLE` as `Layer(0)` (unregistered crates fail `cargo xtask layers` `Unregistered`; Layer/Shared crates are included in `cargo xtask wasm` via `main.rs:wasm_check`). Keep it pure std/serde, no fs/threads.
- `crates/ui-egui/src/cloud.rs`: observer trait + installed field on `SolveApp` (initialized unconditionally in `SolveApp::new` beside `design_watch`/`open_designs_seen`, `lib.rs:1824`); dispatch only enqueues non-blockingly (no I/O on window thread) and ignores observer errors so local result/status is unchanged. Call it from `post_design_saved_for` (`control.rs:158`, before `watch.subscribed`) and `post_background_saved` (`control.rs:2609`, before the watch check), yielding one notification per success for active, off-screen, closed-tab (`save_job.rs:374`), async Save All (`:753`), sync Save All (`:1008`), programmatic (`lib.rs:2486`) and background control saves (`control_job.rs:2286`).
- Open landing event: one helper in `cloud.rs` called beside the three `Kind::Open` landing sites (`file_load.rs:2828`, `:3185`, `lib.rs:3156`) after the existing `design_opened` call, with `document_id`, `path`, `read_only` and the existing link warning/state from the open reply/session (`link_warning` schema `engine/src/schema/file.rs:1707`); no event on failed opens, inserts or reuse-without-open.
- Tests in existing modules: `save_job.rs` tests module (active/off-screen/closed-tab/Save All async+sync/programmatic, zero events + dirty preserved on failure, observer error leaves local result unchanged, all with `DocumentWatch` unsubscribed); `file_load.rs` tests module (linked two-part open, missing-link warning, failed open zero events); `crates/ui-egui/src/cloud/tests.rs` (module `ui_egui::cloud::tests`, matches `cloud::`) for boundary/capability/fake/OneDrive signed-out and the regression; `crates/cloud` lib tests. Static `#[test]` count in the existing filtered modules: `save_job` 37, `file_load` 62, `control` 122 (221; not run here per RL8).
- REGRESSION: `unsubscribed_save_reaches_cloud_observer_once` — file `crates/ui-egui/src/cloud/tests.rs`, level B component with fakes; run `cargo test --locked --profile ci -j 2 -p solidcraft-ui-egui --lib -- cloud::tests::unsubscribed_save_reaches_cloud_observer_once --exact`. Note: because this is NEW-CODE, pre-fix it cannot fail by assertion (new crate/module absent → load/compile error); no existing API can observe the absent hook. Keep green: `solidcraft-cloud --lib`, ui-egui `save_job:: file_load:: control:: cloud::` (incl. `control.rs:5289,5294,5324` and `save_job.rs:1544`), engine linked tests, `cargo check -p solidcraft --all-targets`, doc spline test, `cargo xtask layers`, `cargo xtask skills`.

ALTERNATIVES CONSIDERED
- Attach the cloud boundary to `DocumentWatch`/new control events: rejected — subscriber-gated (`control.rs:158-161,2609`) and misses signed-out/idle use, and would alter control protocol.
- Put hooks inside `Session::execute`/engine `file.save`/`doc.open`: rejected — engine has no tab/host context and ordinary/CLI local saves must stay independent of cloud services; also breaks layering direction.
- Separate `solidcraft-cloud-onedrive` crate now: rejected — item TEST-CMD covers only `solidcraft-cloud`; one crate with `onedrive` module keeps the trait boundary and signed-out proof in scope, with M1 free to split if needed.

RISK / BLAST RADIUS
Touched: new `crates/cloud`, `xtask/src/layers.rs` TABLE entry, root `Cargo.toml`/`Cargo.lock`, `crates/ui-egui/Cargo.toml`, `lib.rs`, `control.rs`, `save_job.rs`/`file_load.rs` tests, new `cloud.rs`. Must NOT change: local save/open success/failure semantics, dirty-state handling, `design.saved`/`design.opened` payloads or ordering, file formats, engine/doc/io geometry or link resolution, worker threading, any UI/toggle/title-bar (no placeholder UI), or add network login. `SolveApp` initializers already use `..` destructuring except `SolveApp::new`; watch test globals (`DocumentWatch` statics) remain untouched. The observer must never block or perform I/O on the window thread.

QUESTION FOR ARCHITECT
Confirm the package layout: one new crate `solidcraft-cloud` (`crates/cloud`, `Layer(0)`, wasm-safe, containing the provider-neutral boundary plus signed-out `onedrive` module implementing the trait) rather than a separate `solidcraft-cloud-onedrive` crate that the item's TEST-CMD would not build?

## LESSONS PROPOSED
- Any new workspace crate must be registered in `xtask/src/layers.rs` `TABLE` or `cargo xtask layers` fails `Unregistered`; classifying it `Layer(_)`/`Shared` also adds it to the wasm check set (`xtask/src/main.rs:wasm_check`), so keep it platform-neutral.
- Save notification paths all converge on `control::post_design_saved_for` (`control.rs:151`) except background control-job saves via `post_background_saved` (`control.rs:2607`); closed-tab off-screen posts only at `save_job.rs:374`, while tab-present off-screen/Save All metadata go through `adopt_saved_metadata` (`:739`), so dispatching a cloud observer before the `watch.subscribed()` checks gives exactly one event per success without touching callers.
