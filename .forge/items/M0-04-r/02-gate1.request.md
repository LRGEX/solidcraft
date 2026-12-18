# Gate 1 request — item M0-04-r (2026-12-18T11:15:00.424Z)

Ledger: .forge/ledger.md — read it together with this request.
Gate rules live in CLAUDE.md at the repo root.

## Input 1

### Investigator packet

ITEM / TIER
M0-04-r — Add permanent cloud interface and signed-out OneDrive adapter with save/open coverage · Tier 2 · code · NEW-CODE

SYMPTOM
Deliverable absent. MEASURED at HEAD `262e1722d5c1ed9196f7501806a6ca098a6c24dd` (read-only inspection): `ls crates` has no `cloud`; `grep -rn solidcraft-cloud Cargo.toml Cargo.lock crates/ xtask/` has no hit; no `ui-egui/src/cloud.rs` or `cloud/` directory. Retry branch `escalated/M0-04` is at `ce02c512a5` with no cloud code (`git ls-tree -r escalated/M0-04 --name-only | grep crates/cloud` empty), so there is no record code. Both Gate 1 fixes are already in `.forge/items/M0-04-r/item.md`: TEST-CMD now includes `control_job::`, `file_load_ui_tests::` and `cargo xtask wasm` (MEASURED). No tests executed (RL8); counts are a static `#[test]`/cfg scan.

ROOT CAUSE
MEASURED by source inspection:
- Save notification is subscriber-gated: `crates/ui-egui/src/control.rs:156-159` `let watch = app.design_watch; if !watch.subscribed() { return; }`; `control.rs:2607-2609` `post_background_saved` does `if watch.subscribed() && !events.is_empty() { ... }`. Unsubscribed local saves produce zero notifications.
- All save successes funnel through `post_design_saved_for`: active `save_job.rs:332,539`; off-screen tab/closed-tab `adopt_off_screen` `save_job.rs:367-374` (`post_design_saved_for` at `:374`) and adopted metadata `:739`; async Save All `:753` (inside `adopt_saved_metadata`), sync Save All `:1008`; programmatic `lib.rs:2484-2487`; control active saves via `save_job.rs:332`.
- Background control saves bypass that: `control.rs:2958-2962` pushes `BackgroundSavedEvent`; `control_job.rs:2285-2286` calls `post_background_saved`; entered from `control_job.rs:2528` `drain_background_chat_jobs` and `:2694` `run_background_control_request`. A queued request targeting a background tab (`document` param, `documents.rs:2484-2547`) runs through this path.
- Open landing: `Kind::Open` covers `doc.open` and `file.import` (`file_load.rs:256,1325,1411` plugin_import); successful landing calls `documents::design_opened` at `file_load.rs:3185` (shown/importer), `file_load.rs:2828` (behind), `lib.rs:3156` (programmatic). Failed opens never land; save failure branch `save_job.rs:557-559` never posts.
- Wasm guard: `xtask/src/main.rs:793-817` checks every metadata crate classified `Layer(_)`/`Shared` plus `solidcraft-web`/`ui-kit-gallery`; `xtask/src/layers.rs:235-237` classifies by `short_name` (strips `solidcraft-`) from `TABLE`; unregistered crates fail `xtask layers` (`layers.rs:352`). Adding `("cloud", Class::Layer(0))` to `TABLE` includes `solidcraft-cloud` in the wasm guard (MEASURED static logic).
- Actual filtered counts (static scan, Windows-active; unix-cfg tests excluded): `save_job::` 33 (37−4), `file_load::` 57 (62−5), `control::` 122, `control_job::` 25, `file_load_ui_tests::` 78 (80−2) = **315 existing UI tests**; `cloud::` 0 existing. Engine filter: `an_assembly_file_links_a_part_file` 1 + `design_link::` 12 (15−3 unix) + `component_link::` 99 (100−1 unix) = **112**; doc spline test 1.

INVESTIGATOR AGREEMENT
single investigator

PLAN + TEST RADIUS
- Add `crates/cloud` (`solidcraft-cloud`, Layer 0, std-only/wasm-safe, no workspace deps): provider-neutral opaque IDs, `Capabilities`, provider trait, test fake, and signed-out `onedrive` module implementing the trait (capability report only; no network/login/UI/toggle/provider). Register `("cloud", Class::Layer(0))` in `xtask/src/layers.rs` TABLE; add workspace dependency and unconditional `solidcraft-ui-egui` dependency; update `Cargo.lock`.
- Add `crates/ui-egui/src/cloud.rs` with an always-installed observer field on `SolveApp` (beside `design_watch`, `lib.rs:1477,1824`), observer trait with enqueue-only non-blocking dispatch, ignored observer errors, recorder fake, signed-out OneDrive boundary. Invoke before the watch checks in `control::post_design_saved_for` (`control.rs:156`) and per event in `post_background_saved` (`control.rs:2607-2618`): exactly one event for active/off-screen/closed-tab/async Save All/sync Save All/programmatic/background-control saves; zero on failure/cancel/refusal/disk-prompt, dirty state preserved.
- Open landing: call one `cloud` helper after `design_opened` at `file_load.rs:3185` (shown, including `file.import` importer opens), `file_load.rs:2828` (behind), `lib.rs:3156` (programmatic); payload includes `document_id`, `path`, `read_only`, warnings/link_warning from the reply (`engine/src/schema/file.rs:1703-1707`); no event for inserts/rewrites/failed opens. No preview/GLB (M0-05).
- Tests: existing `save_job.rs`, `file_load.rs`, `control.rs`, `control_job.rs` modules for save/open/failure/observer-bug paths with unsubscribed `DocumentWatch`; required regressions in `crates/ui-egui/src/cloud/tests.rs` under `cloud::tests`: `unsubscribed_save_reaches_cloud_observer_once` and `unsubscribed_background_control_save_notifies_cloud_observer_once` (queued background control save targeting a background tab's `document_id`, one event on success, zero + unchanged dirty on failure). Cover importer landing (`file.import`) and linked two-part open/missing link. Level B (component with fakes). Run each: `cargo test --locked --profile ci -j 2 -p solidcraft-ui-egui --lib -- cloud::tests::<name> --exact`.
- Keep all item TEST-CMD checks green: `solidcraft-cloud --lib`, UI filter (315 existing + new), engine filter (112 existing), `cargo check -p solidcraft --all-targets`, doc spline test, `cargo xtask layers`, `cargo xtask skills`, `cargo xtask wasm`. Keep existing `DocumentWatch` protocol/payloads and local save/open semantics untouched. NEW-CODE caveat: pre-fix fails by compile/load (crate/module absent), not assertion; there is no record code.

ALTERNATIVES CONSIDERED
- Publish through `DocumentWatch` or a new control event: rejected — subscriber-gated (`control.rs:156-159,2609`), misses signed-out local use and changes control protocol.
- Hook inside engine `Session::execute`/`file.save`/`doc.open`: rejected — no tab/host context, breaks layering, couples CLI/engine local saves to cloud and misses background control batching.

RISK / BLAST RADIUS
Touches new `crates/cloud`, root `Cargo.toml`/`Cargo.lock`, `crates/ui-egui/Cargo.toml`, `xtask/src/layers.rs` TABLE, `lib.rs`, `control.rs`, new `cloud.rs`/`cloud/tests.rs`, and existing test modules. Must NOT change: local save/open success/failure semantics, dirty state, `design.saved`/`design.opened` payloads/order, subscription behavior, file formats/links, worker threading, or add any UI/toggle/title-bar/login/network. Observer dispatch must stay non-blocking with no I/O on the window thread.

QUESTION FOR ARCHITECT
Confirm NEW-CODE fail-before is accepted for the two regressions (absent crate/module → compile/load failure, not assertion), since `escalated/M0-04` carries no record code.

## LESSONS PROPOSED
- `post_background_saved` (`control.rs:2607`) is called only when `saved_events` or recent paths exist (`control_job.rs:2285`), so a failed background control save posts nothing; tests must still pin dirty-state preservation on the background session.

## Item

ITEM: M0-04-r — Add the permanent cloud interface and signed-out OneDrive adapter with save and open coverage
Architect: no PRE-FIX — escalation class "gate1 rejected twice" does not prove the code wrong; add PRE-FIX: escalated/M0-04 by hand if the record code is the true pre-fix
TIER: 2
KIND: code
USER-SPEC: .forge/cloud-spec.md (locked 2026-12-18)
GATE-EFFORT: medium
TEST-CMD: cargo test --locked --profile ci -j 2 -p solidcraft-cloud --lib
TEST-CMD: cargo test --locked --profile ci -j 2 -p solidcraft-ui-egui --lib -- save_job:: file_load:: control:: cloud:: control_job:: file_load_ui_tests::
TEST-CMD: cargo test --locked --profile ci -j 2 -p solidcraft-engine --lib -- an_assembly_file_links_a_part_file design_link:: component_link::
TEST-CMD: cargo check --locked --profile ci -j 2 -p solidcraft --all-targets
TEST-CMD: cargo test --locked --profile ci -j 2 -p solidcraft-doc --lib a_closed_control_spline_design_saves_and_reopens_unchanged
TEST-CMD: cargo xtask layers
TEST-CMD: cargo xtask skills
TEST-CMD: cargo xtask wasm
NEW-CODE: true
SYMPTOM: The desktop needs a permanent integration boundary independent of provider types.

Use the reviewed hook map. Keep a small Rust boundary with provider-neutral IDs, capability reporting and a fake for tests. Wire desktop unconditionally. Preserve offline account-free local use and wasm builds. No removable cloud switch, network login, placeholder UI or extra providers. Verify dependency direction and local save behavior.

Read .forge/cloud-spec.md and AGENTS.md. Work on the fork only. No upstream writes, issues, PRs, pushes or Forge edits by roles. Leave Git publication to the runner.
Use one Layer 0 crate named solidcraft-cloud with a signed-out onedrive module behind the provider-neutral interface. Keep desktop integration unconditional.

Architect review of docs/cloud/integration.md and M0-03 Gate 2: keep observer dispatch independent of DocumentWatch subscriptions. Use the existing save and open completion paths. Exercise signed-out local behavior with a fake recorder and no subscribers. Require one notification per success for active, off-screen, closed-tab (save_job.rs:374), asynchronous Save All adoption (:753), synchronous Save All posting (:1008) and programmatic saves. Verify zero notifications and preserved dirty state on failure. Cover successful linked open, missing links and failed opens. Observer failure must leave local results unchanged. Keep I/O off the UI thread. Use existing test modules. Check actual filtered test counts and revise scope at Gate 1 if needed. Leave preview generation to M0-05.

RE-RUN (created by `run.ts rerun`): re-run of M0-04, escalated — gate1 rejected twice (last: The item’s TEST-CMD omits `control_job::`, `file_load_ui_tests::` and `cargo xtask wasm`. Add all three before building.) [decision 04]
Base branch: dev. Gate 2 decisions: (none recorded)
Auditor results: (none recorded)
Gate 1 decision (newest): .forge/items/M0-04/04-gate1.decision.md
The builder may reuse the record code; the auditors judge it fresh.

Carry forward both Gate 1 decisions from M0-04 and the test plan in 03-investigator.result.md. Include both regression tests in crates/ui-egui/src/cloud/tests.rs under cloud::tests:
- unsubscribed_save_reaches_cloud_observer_once
- unsubscribed_background_control_save_notifies_cloud_observer_once

Exercise the separate post_background_saved path through a queued background control save with DocumentWatch unsubscribed. Check exactly one event per success, none on failure, and unchanged dirty state on failure. Cover the file import landing path and verify actual filtered test counts for every affected group. Verify the new crate is included in the wasm guard. Keep existing checks. Use two Cargo jobs for guards as well as focused builds to bound memory.

---
Decision: reply with the decision line as exactly one of:
APPROVE (optionally followed by — <short note>)
REJECT: <reason>
ASK_USER: <question>
The runner writes .forge/items/M0-04-r/02-gate1.decision.md from this reply.
A preamble may come before the decision line and notes may follow it, but output the decision line EXACTLY ONCE — a second, different decision line makes the decision unparseable. If you APPROVE a plan that changes the item's scope from item.md (re-scope), the notes MUST state the amended scope in full, starting with AMENDED SCOPE:
(the decision file number must match this request: 02)
