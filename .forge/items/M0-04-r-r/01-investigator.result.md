ITEM / TIER
M0-04-r-r — Verify and finish the cloud interface, signed-out OneDrive adapter and save/open observers · Tier 2 · code · NEW-CODE true

SYMPTOM
MEASURED at HEAD `ca3490add3` (dev / forge/M0-04-r-r): deliverable absent — `ls crates/cloud` → “No such file or directory” (exit 2); `git merge-base --is-ancestor 9623254521 HEAD` → no. The recorded work exists only on `escalated/M0-04-r` at `9623254521` (16 files, +1154/−14; code tree of its parent `262e1722d5` equals HEAD except `.forge`). Unverified: `target/ci/deps/` has `solidcraft_cloud-e26844578e47bce1.exe` (16:17) but no `solidcraft_ui_egui-*.exe` test binary; ledger records 3 cloud unit tests passed and the UI build interrupted. Static review found one new test that will fail by assertion (below). Tests not executed here (RL8).

ROOT CAUSE
1. Missing deliverable on item branch: the patch was only preserved on `escalated/M0-04-r`; HEAD is the pre-change base (`git diff --stat 9623254521 HEAD -- ':!.forge'` shows the whole cloud patch removed). Builder must apply the record diff, not merge that branch.
2. Recorded test defect (MEASURED by source trace): in `crates/ui-egui/src/cloud/tests.rs`, `linked_assembly` saves the assembly with `a.execute("file.save", &json!({}))`. Default `Session.linked_bodies = true` (`crates/engine/src/lib.rs:2769`; `crates/engine/src/cmd/file.rs:3381-3382`), so the link’s bodies stay embedded (`file.rs:4217-4219`) and `left_out` is false (`component_link.rs:258-264`). At open, `OpenChecks.link_warning` is only `component_link_open_warning` (`file.rs:2634-2636`), which reports cycles/incomplete walks only (`design_link.rs:682-695`), and `read_left_out_bodies` returns empty when no link is left out (`component_link.rs:950-953`); `opened_warnings` (`file.rs:3080`) is built only from those fields. Deleting `part` therefore yields `warnings: None`, `link_warning: None`; `missing_link_open_notifies_cloud_observer_with_warning` fails `assert!(event.link_warning.is_some() || !event.warnings.is_empty(), ...)`. Existing engine proof: saved-with-bodies assembly keeps payloads (`component_relink_tests.rs:2774-2781`); missing link warns only when saved `linked_bodies: false` (`component_relink_tests.rs:3016-3028`: `errors: 1`, warning “has no bodies”).
Other patch pieces match the approved hook map (save hooks in `control.rs:151-171,2607-2650`; open hooks `file_load.rs:2828,3184`, `lib.rs:3156`; `("cloud", Layer(0))` includes the crate in `wasm_check`, `xtask/src/main.rs:802-817`); no other defect found statically.

INVESTIGATOR AGREEMENT
single investigator

PLAN + TEST RADIUS
- Apply `git diff 9623254521^ 9623254521` onto the item branch (no merge). Keep the recorded implementation otherwise unchanged.
- Fix the missing-link fixture: give `linked_assembly` a `linked_bodies: bool` parameter (or a second helper) and, for `missing_link_open_notifies_cloud_observer_with_warning`, save the assembly with `"linked_bodies": false` while the part exists, then delete the part and open. Expect `doc.open` `errors: 1`, warnings containing “has no bodies” (`component_relink_tests.rs:3016-3027`), one `OpenedDesign` with non-empty warning/link data, session clean. Keep default saved-with-bodies fixture for `linked_open_notifies_cloud_observer_once` (expects empty warnings).
- Build/test with `-j 2`, reuse `target/ci`, background logs outside the repo; run all eight TEST-CMDs. Expected filtered counts (static, Windows-active): `cloud::` 11 (new), `save_job::` 35 (33+2), `file_load::` 57, `control::` 122, `control_job::` 25, `file_load_ui_tests::` 79 (78+1) = 329 (315 existing + 14 new); confirm by actual run/list output.
- REGRESSION (both level B, component with fakes; pre-fix fails by compile/load accepted in M0-04-r 02-gate1):
  `unsubscribed_save_reaches_cloud_observer_once` — `crates/ui-egui/src/cloud/tests.rs`
  `unsubscribed_background_control_save_notifies_cloud_observer_once` — same file
  Run each: `cargo test --locked --profile ci -j 2 -p solidcraft-ui-egui --lib -- cloud::tests::<name> --exact`
- Keep green: all eight item TEST-CMD lines (`solidcraft-cloud --lib`; UI filter `save_job:: file_load:: control:: cloud:: control_job:: file_load_ui_tests::`; engine linked filter; `cargo check -p solidcraft --all-targets`; doc spline test; `cargo xtask layers`; `cargo xtask skills`; `cargo xtask wasm`).

ALTERNATIVES CONSIDERED
- Keep the saved-with-bodies assembly and drop the warning assertion: rejected — item requires missing-link coverage, and asserting only an open event would not prove warning propagation.
- Make engine `doc.open` warn about missing linked files even when bodies are embedded: rejected — changes engine/file semantics outside M0-04’s observer scope; M0-04 must forward the existing reply.

RISK / BLAST RADIUS
Patch touches new `crates/cloud` (5 files), root `Cargo.toml`/`Cargo.lock`, `crates/ui-egui/Cargo.toml`, `xtask/src/layers.rs` TABLE, `lib.rs`, `control.rs`, `file_load.rs`, `save_job.rs`, new `cloud.rs`/`cloud/tests.rs`, `file_load_ui_tests.rs`. Must NOT change: local save/open success/failure/dirty semantics, `design.saved`/`design.opened` payloads or ordering (moved `previous_path` computation yields the same value), `DocumentWatch` subscription behavior, engine/doc/io code, file formats/link resolution, worker threading, any UI/toggle/title-bar/login/network. `BackgroundSavedEvent.disk` becomes `Option<FileStamp>` (`control.rs:2592,2995`), mapped back to identical JSON (`control.rs:2650`). Observer dispatch only enqueues to a once-per-process `cloud-observer` thread; no I/O on the window thread.

QUESTION FOR ARCHITECT
none

## LESSONS PROPOSED
- `doc.open` produces missing/unreadable link warnings only for links saved without bodies (`linked_bodies: false`): `OpenChecks.link_warning` checks cycles only (`engine/src/cmd/design_link.rs:682-695`) and `read_left_out_bodies` returns empty when bodies are embedded (`component_link.rs:258-264,950-953`). Fixtures expecting a missing-link warning must save with `linked_bodies: false` before deleting the part (evidence: `component_relink_tests.rs:2774-2781,3016-3028`).
- Recovery record `9623254521` on `escalated/M0-04-r` holds the full 16-file cloud patch relative to `262e1722d5`; apply its diff on the item branch, and note `target/ci/deps` already has a built `solidcraft_cloud` test exe but no ui-egui test exe.
