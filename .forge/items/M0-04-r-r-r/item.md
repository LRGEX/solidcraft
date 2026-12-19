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
