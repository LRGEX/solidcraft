# Gate 1 request — item M0-04-r-r-r (2026-12-19T01:27:37.341Z)

Ledger: .forge/ledger.md — read it together with this request.
Gate rules live in CLAUDE.md at the repo root.

## Input 1

### Investigator packet

ITEM / TIER
M0-04-r-r-r — Verify the cloud observers with a Rust regression loaded by the original desktop test suite · Tier 2 · code · NEW-CODE true

SYMPTOM
MEASURED at HEAD `21e5c8048a` (forge/M0-04-r-r-r): deliverable absent — `ls crates/cloud` → “No such file or directory” (exit 2); `grep -n "^pub(crate) mod cloud;\|mod file_load_ui_tests;" crates/ui-egui/src/lib.rs` → only `328:mod file_load_ui_tests;`, no cloud module. The implementation exists only on `escalated/M0-04-r-r` at `e13b40d90d`. Prior fail-before (`.forge/items/M0-04-r-r/05-failbefore.result.md`) recorded `copied test files: -` and before exit 0 with zero tests. I did not re-run Cargo here (read-only role, RL8). Recorded on e13 (`04-builder.result.md`): cloud 3 passed; UI filter 324 passed/5 ignored; both named save regressions passed; layers/skills exit 0; four checks not run.

ROOT CAUSE
- Deliverable absent on the item branch; non-`.forge` tree at HEAD equals `ca3490add3` (MEASURED `git diff --name-status ca3490add3..HEAD -- . ':!.forge'` empty). Recovered diff `ca3490add3..e13b40d90d` is 16 files, +1154/−14, and applies cleanly: `git diff ca3490add3..e13b40d90d -- . ':!.forge' | git apply --check -` exit 0. e13 = `dada6adcfd` + `e13b40d90d`; `e13b40d90d` fixes the missing-link fixture with `linked_bodies: false` (`cloud/tests.rs:204-245`, only file touched, 5+/5−).
- Old fail-before selected zero tests because Rust test files were not copied. HEAD’s `.forge/runner.config.json` now has testPaths `(^|/)([^/]+_)?tests?[.]rs$` (MEASURED `grep -E` matches `crates/ui-egui/src/file_load_ui_tests.rs`) and loadErrorPatterns `error\[E0433\]: cannot find \`cloud\` in the crate root`. `lib.rs:328` already declares `#[cfg(test)] mod file_load_ui_tests;` while `cloud` is absent; the recovered diff appends `file_import_landing_notifies_cloud_observer_once` to that file (`e13 file_load_ui_tests.rs:3412`), referencing `crate::cloud::Recorder/Cloud/Origin` and `h.app.cloud`. MEASURED with rustc 1.99.1 on a temp snippet: `error[E0433]: cannot find \`cloud\` in the crate root` (exit 1) — exact configured pattern. So the copied test fails pre-fix by the missing cloud module, not unrelated errors.
- Observer mechanism at e13 (MEASURED source): `cloud::saved` runs before the `DocumentWatch` `subscribed()` early return at `control.rs:174` and `:2634`; `save_job.rs:374,747,1017` cover closed/off-screen, Save-All adoption and sync Save-All; programmatic saves use `lib.rs:2490`→`control.rs:149`; opens call `cloud::opened` at `file_load.rs:2831,3200`, `lib.rs:3161` (`file.import` maps to `Kind::Open`, `file_load.rs:1325`). Both required save regressions exist at `cloud/tests.rs:26,48`.

INVESTIGATOR AGREEMENT
single investigator

PLAN + TEST RADIUS
- Apply `git diff ca3490add3..e13b40d90d -- . ':!.forge'` to forge/M0-04-r-r-r; do not merge the record branch or touch `.forge`/Forge; keep all 16 files and the `linked_bodies: false` fixture fix. Commit explicit paths only; reuse `target/ci`, `-j 2`.
- Primary REGRESSION (level B, component with fakes/Harness): `file_import_landing_notifies_cloud_observer_once` — `crates/ui-egui/src/file_load_ui_tests.rs` — `cargo test --locked --profile ci -j 2 -p solidcraft-ui-egui --lib -- file_load_ui_tests::file_import_landing_notifies_cloud_observer_once --exact`. Require exactly 1 passed after; before evidence must show the missing cloud module; any zero-test filter is a blocker.
- Secondary named regressions (verify each separately by exact name, same command prefix): `cloud::tests::unsubscribed_save_reaches_cloud_observer_once`; `cloud::tests::unsubscribed_background_control_save_notifies_cloud_observer_once` (`crates/ui-egui/src/cloud/tests.rs`).
- NEW-TESTS-CMD must run all 17 new tests (3 `crates/cloud/src/tests.rs`, 11 `cloud::tests`, 2 `save_job`, 1 `file_load_ui_tests`) and report 17 passed; quote exact counts.
- Run all eight TEST-CMDs; expected e13 counts: cloud 3 passed; UI filter 324 passed/5 ignored (save_job 35, file_load 57, control 122, cloud 11, control_job 25, file_load_ui_tests 79 = 329); engine filter, `solidcraft --all-targets`, doc spline, xtask layers/skills/wasm must exit 0. Wasm guard includes `solidcraft-cloud`: `xtask/src/layers.rs` adds `("cloud", Layer(0))` and `wasm_check` (`xtask/src/main.rs:802-817`) selects every Layer/Shared crate.

ALTERNATIVES CONSIDERED
- Put the primary regression only in the new `cloud/tests.rs`: rejected — fail-before copies test paths, but the new cloud module/crate does not exist pre-fix, so that copied file is never compiled and the pre-fix run again selects zero tests (the M0-04-r-r failure).
- Merge or cherry-pick `escalated/M0-04-r-r` instead of applying the diff: rejected — recovery forbids merging the record branch; the diff applies cleanly and avoids importing record commits/`.forge` state.

RISK / BLAST RADIUS
16 files: new `crates/cloud/{Cargo.toml,src/{lib,fake,onedrive,tests}.rs}`, root `Cargo.toml`/`Cargo.lock`, `crates/ui-egui/Cargo.toml`, `xtask/src/layers.rs`, `crates/ui-egui/src/{lib,control,file_load,save_job}.rs`, new `cloud.rs`/`cloud/tests.rs`, `file_load_ui_tests.rs`. Must NOT change: local save/open success/failure/dirty semantics, `DocumentWatch` payloads/order/subscription, `BackgroundSavedEvent` JSON mapping, engine/doc/io/file formats, UI/toggles/login/network, wasm builds. Observer dispatch only enqueues to a worker (`cloud.rs:150-159`) and catches observer failures (`cloud.rs:82-91`).

QUESTION FOR ARCHITECT
none

## LESSONS PROPOSED
- At pre-fix `crates/ui-egui/src/lib.rs:328`, only `file_load_ui_tests` is declared; new `cloud/*` test modules are not compiled when copied. Appending the importer regression to the existing declared module makes fail-before hit `error[E0433]: cannot find \`cloud\` in the crate root` (MEASURED with rustc 1.99.1), matching `.forge/runner.config.json` loadErrorPatterns.
- [runner] Rust 1.99.1 emits `error[E0433]: cannot find \`cloud\` in the crate root` (not “could not find”); fail-before loadErrorPatterns must match the exact wording.

## Item

ITEM: M0-04-r-r-r — Verify the cloud observers with a Rust regression loaded by the original desktop test suite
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


Carry forward both Gate 1 decisions from M0-04 and the test plan in 03-investigator.result.md. Include both regression tests in crates/ui-egui/src/cloud/tests.rs under cloud::tests:
- unsubscribed_save_reaches_cloud_observer_once
- unsubscribed_background_control_save_notifies_cloud_observer_once

Exercise the separate post_background_saved path through a queued background control save with DocumentWatch unsubscribed. Check exactly one event per success, none on failure, and unchanged dirty state on failure. Cover the file import landing path and verify actual filtered test counts for every affected group. Verify the new crate is included in the wasm guard. Keep existing checks. Use two Cargo jobs for guards as well as focused builds to bound memory.





Recovery record: escalated/M0-04-r-r at e13b40d90d. Builder only, review and reuse the complete implementation diff ca3490add3..e13b40d90d, including the linked_bodies: false fixture correction. Do not merge the record branch or use it as the pre-fix. See .forge/items/M0-04-r-r/02-gate1.decision.md, 04-builder.result.md and 05-failbefore.result.md. All eight checks remain required. The prior investigator and auditors are evidence only.

The pre-fix Cargo invocation selected no tests. The project now copies Rust test files. The original lib.rs already declares file_load_ui_tests but does not declare cloud. Use the genuine existing importer regression in crates/ui-egui/src/file_load_ui_tests.rs as the primary REGRESSION. Keep the two save regressions above and verify both separately by exact name. Include all new tests in NEW-TESTS-CMD. Report the following exact primary command in the builder result:
REGRESSION: file_import_landing_notifies_cloud_observer_once
REGRESSION-CMD: cargo test --locked --profile ci -j 2 -p solidcraft-ui-egui --lib -- file_load_ui_tests::file_import_landing_notifies_cloud_observer_once --exact

Require one passing test after implementation. Verify the before evidence names the missing cloud module in the copied test, not unrelated errors. Report any zero-test filter as a blocker. Keep two Cargo jobs, monitor long compilations via short progress checks, preserve target/ci, commit verified steps and leave time for all guards. Do not change Forge.

---
Decision: reply with the decision line as exactly one of:
APPROVE (optionally followed by — <short note>)
REJECT: <reason>
ASK_USER: <question>
The runner writes .forge/items/M0-04-r-r-r/02-gate1.decision.md from this reply.
A preamble may come before the decision line and notes may follow it, but output the decision line EXACTLY ONCE — a second, different decision line makes the decision unparseable. If you APPROVE a plan that changes the item's scope from item.md (re-scope), the notes MUST state the amended scope in full, starting with AMENDED SCOPE:
(the decision file number must match this request: 02)
