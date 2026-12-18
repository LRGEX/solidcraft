ITEM / TIER
M0-04 — Add permanent desktop cloud integration boundaries and isolate OneDrive behind a Rust interface · Tier 2 · code · NEW-CODE true

SYMPTOM
Deliverable absent (NEW-CODE). MEASURED at HEAD `ce02c512a53ba0f76cccadd25424d02105ac5e9d`: `ls crates` has no `cloud`; `grep -rn "solidcraft-cloud" Cargo.toml Cargo.lock crates/` has no hits; no `cloud` module in `crates/ui-egui/src`. Retry-measured coverage gap: item TEST-CMD UI filters omit `control_job::` and `file_load_ui_tests::` (25 + 78 Windows-active tests), and guards omit `cargo xtask wasm`.

ROOT CAUSE
MEASURED by source inspection (RL8, tests not executed):
- Save notification hooks are subscriber-gated: `control.rs:158-161` returns before posting unless `watch.subscribed()`; `control.rs:2607-2609` gates `post_background_saved` on `watch.subscribed() && !events.is_empty()`. All save successes funnel through `post_design_saved_for` (`control.rs:151`: active `save_job.rs:332,539`, closed-tab `:374`, adopted metadata `:739`/async Save All `:753`, sync Save All `:1008`, programmatic `lib.rs:2486`) except background control-tab saves, which push `BackgroundSavedEvent` at `control.rs:2961` and call `post_background_saved` via `control_job.rs:2285-2286` from `run_background_control_request` (`:2694`) / `drain_background_chat_jobs` (`:2528`). Unsubscribed => zero notification.
- Open landing is `Kind::Open` (`file_load.rs:1325` maps `doc.open` and `file.import`; `:256` selects `file.import` for plugin-import opens) at `file_load.rs:3185` (shown/importer), `:2828` (behind), and `lib.rs:3156` (programmatic `doc.open`). Failed opens never land. Importer opens are covered by the 78 active `file_load_ui_tests` tests.
- Wasm guard: `cargo xtask wasm` (`xtask/src/main.rs:793`) checks every crate classified `Layer(_)`/`Shared` plus `solidcraft-web`/`ui-kit-gallery` (`:802-817`); a `Layer(0)` `crates/cloud` is included automatically once registered in `xtask/src/layers.rs` TABLE (`classify` strips `solidcraft-`, `:232-235`).
- Actual filtered counts (static `#[test]` scan; Windows-active): `save_job::` 33 (37 less 4 `cfg(unix)`), `file_load::` 57 (62 less 5 unix), `control::` 122, `control_job::` 25, `file_load_ui_tests::` 78 (80 less 2 unix) = **315 existing tests selected**, `cloud::` 0 existing.

INVESTIGATOR AGREEMENT
single investigator

PLAN + TEST RADIUS
- Add `crates/cloud` (`solidcraft-cloud`, workspace lints, no workspace deps, std-only/wasm-safe): provider-neutral opaque IDs, `Capabilities`, provider trait, test fake, and signed-out `onedrive` module implementing the trait (capability report only; no network/login/UI/toggle/provider). Register `("cloud", Class::Layer(0))` in `xtask/src/layers.rs` TABLE; add workspace dep and unconditional `solidcraft-ui-egui` dep. Unit tests in the crate.
- Add `crates/ui-egui/src/cloud.rs` with an always-installed observer field on `SolveApp` (init beside `design_watch`, `lib.rs:1824`), observer trait with enqueue-only/non-blocking dispatch and ignored observer errors, recorder fake, and signed-out OneDrive boundary. Call it before the watch checks in `control::post_design_saved_for` (`control.rs:158`) and per `BackgroundSavedEvent` in `post_background_saved` (`control.rs:2608`): one event for active/off-screen/closed-tab/async Save All/sync Save All/programmatic/background-control saves; zero on all failure, cancel, refusal and disk-prompt branches.
- Open landing: call one `cloud` helper after `design_opened` at `file_load.rs:3185` (shown, including `file.import` importer opens), `file_load.rs:2828` (behind), and `lib.rs:3156` (programmatic `doc.open`), payload `document_id`, `path`, `read_only`, `link_warning`/warnings from the open reply (`engine/src/schema/file.rs:1707`) or session; no event for inserts, reuse-without-open or failed opens. No preview/GLB work (M0-05).
- Tests: existing `save_job.rs`, `file_load.rs`, `control_job.rs` `mod tests` for all save/open paths with an unsubscribed `DocumentWatch`, linked two-part open, missing-link warning, failed open, failure preserves dirty state, observer `Err` leaves local result/status unchanged, background control save via `Harness::call_queued` to a background document; new cloud module tests in `crates/ui-egui/src/cloud/tests.rs` (`#[cfg(test)] mod tests;`). Add `cloud::`-filtered regression below. Existing importer tests in `file_load_ui_tests.rs` stay green and now run in TEST-CMD.
- Updated TEST-CMD/guards: add `control_job::` and `file_load_ui_tests::` to the UI filter (`save_job:: file_load:: control:: cloud:: control_job:: file_load_ui_tests::`) and add `cargo xtask wasm`; keep `solidcraft-cloud --lib`, engine linked tests, `cargo check -p solidcraft --all-targets`, doc spline test, `cargo xtask layers`, `cargo xtask skills`. REGRESSION: `unsubscribed_background_control_save_notifies_cloud_observer_once` — `crates/ui-egui/src/cloud/tests.rs`, level B (component with fakes); run `cargo test --locked --profile ci -j 2 -p solidcraft-ui-egui --lib -- cloud::tests::unsubscribed_background_control_save_notifies_cloud_observer_once --exact`. NEW-CODE caveat: pre-fix fails by compile/load (crate/module absent), not assertion; the test asserts exactly one observer event on success and zero events plus preserved dirty state on failure with `DocumentWatch` unsubscribed.

ALTERNATIVES CONSIDERED
- Publish through `DocumentWatch` or a new control event: rejected — subscriber-gated (`control.rs:158-161,2609`), misses signed-out local use and alters control protocol.
- Hook inside engine `Session::execute`/`file.save`/`doc.open`: rejected — engine lacks tab/host context, breaks layering, couples engine/CLI local saves to cloud and misses background control batching semantics.

RISK / BLAST RADIUS
Touches new `crates/cloud`, root `Cargo.toml`/`Cargo.lock`, `crates/ui-egui/Cargo.toml`, `xtask/src/layers.rs` TABLE, `lib.rs`, `control.rs`, new `cloud.rs` plus test files/modules. Must NOT change: local save/open success/failure semantics, dirty state, `design.saved`/`design.opened` payloads/order and watch subscription behavior, file formats, engine/doc/io geometry or link resolution, worker threading, any UI/toggle/title-bar/login/network. Observer dispatch must not block or do I/O on the window thread; existing `DocumentWatch` test globals stay untouched.

QUESTION FOR ARCHITECT
none

## LESSONS PROPOSED
- Background control-tab saves do not pass through `post_design_saved_for`; they are collected in `control.rs:2961` and published only via `post_background_saved` (`control.rs:2607`), so the cloud observer needs a separate call before that watch check.
- `cargo xtask wasm` (`xtask/src/main.rs:793,802-817`) checks all `Layer`/`Shared` crates from `xtask/src/layers.rs` TABLE; registering `solidcraft-cloud` as `Layer(0)` automatically puts it in the wasm guard.
