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
