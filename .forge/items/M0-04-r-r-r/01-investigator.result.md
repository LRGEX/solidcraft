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
