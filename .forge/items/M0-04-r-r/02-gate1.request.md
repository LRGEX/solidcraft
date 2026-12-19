# Gate 1 request — item M0-04-r-r (2026-12-18T13:54:17.300Z)

Ledger: .forge/ledger.md — read it together with this request.
Gate rules live in CLAUDE.md at the repo root.

## Input 1

### Investigator packet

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

## Item

ITEM: M0-04-r-r — Verify and finish the cloud interface, signed-out OneDrive adapter and save and open observers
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

RE-RUN (created by `run.ts rerun`): re-run of M0-04-r, escalated — builder did not finish after 3 continues (last attempt: stall — session log 2026-12-18T12-57-47-151Z_01a2893a-e18f-7015-87e7-9534b4e8db95.jsonl…)
Base branch: dev. Gate 2 decisions: (none recorded)
Auditor results: (none recorded)
Gate 1 decision (newest): .forge/items/M0-04-r/02-gate1.decision.md
The builder may reuse the record code; the auditors judge it fresh.

Recovery from M0-04-r: Gate 1 approved all eight checks. Read .forge/items/M0-04-r/02-gate1.decision.md and inspect git show 9623254521. The record holds the unfinished builder changes, not a tested solution. Builder only: reuse that patch on the item branch after review, without merging the escalation branch. Check for missing edits, run all checks and fix any defects. Recheck both named regressions, including dirty state on the background session. Use the real pre-change base for NEW-CODE. Auditors review the entire change afresh.

The last Rust test compile produced artifacts until four seconds before the 900 s idle cutoff. Keep two jobs. Reuse target/ci. For slow builds use a background process with captured output and exit code outside the repository. Check real progress every 60–120 seconds with short tool calls. Do not leave builds running after role exit. Check disk space before compiling. Preserve caches. Record actual test counts and failures. Commit each verified step as it completes.

---
Decision: reply with the decision line as exactly one of:
APPROVE (optionally followed by — <short note>)
REJECT: <reason>
ASK_USER: <question>
The runner writes .forge/items/M0-04-r-r/02-gate1.decision.md from this reply.
A preamble may come before the decision line and notes may follow it, but output the decision line EXACTLY ONCE — a second, different decision line makes the decision unparseable. If you APPROVE a plan that changes the item's scope from item.md (re-scope), the notes MUST state the amended scope in full, starting with AMENDED SCOPE:
(the decision file number must match this request: 02)
