What changed: no new edits this attempt. Confirmed HEAD `e13b40d90d` carries the recovered 16-file cloud boundary/observer patch (`dada6adcfd`) plus the `linked_bodies: false` missing-link fixture fix (`e13b40d90d`), with no tracked changes and no stray builds. Reviewed the patch against the recovery diff (`9623254521^..9623254521`); only the approved fixture change differs.

Test results (all `-j 2`, `--locked --profile ci`):
- `cargo test ... -p solidcraft-cloud --lib`: 3 passed, 0 failed.
- `cargo test ... -p solidcraft-ui-egui --lib -- save_job:: file_load:: control:: cloud:: control_job:: file_load_ui_tests::`: 324 passed, 5 ignored, 0 failed. Filtered counts: save_job 35, file_load 57, control 122, cloud 11, control_job 25, file_load_ui_tests 79 = 329.
- Both named regressions rechecked individually with `--exact` and passed: `cloud::tests::unsubscribed_save_reaches_cloud_observer_once` and `cloud::tests::unsubscribed_background_control_save_notifies_cloud_observer_once`. Background test also verified failed-save dirty state/path preservation.
- `cargo xtask layers`: exit 0 (73 crates, no layering/solidcore seam violations). `cargo xtask skills`: exit 0 (28 skills consistent). A stale `target/debug` xtask link cache was cleared with `cargo clean -p xtask --profile dev`.
- Not run before the role time boundary: `solidcraft-engine` linked filter, `solidcraft --all-targets` check, `solidcraft-doc` spline test (attempted; it began rebuilding the solidcore dependency chain and was stopped cleanly), `cargo xtask wasm`. No builds were left running.

## LESSONS PROPOSED
- The `ci` test artifacts in `target/ci` were check-only (`rmeta`), so the first test build needed a full dependency codegen pass (~3h); budget accordingly.
- A stale dev-profile xtask link cache failed with `LNK1120` unresolved symbols; `cargo clean -p xtask --profile dev` restored `cargo xtask layers`/`skills`.

REGRESSION: unsubscribed_background_control_save_notifies_cloud_observer_once
REGRESSION-CMD: cargo test --locked --profile ci -j 2 -p solidcraft-ui-egui --lib -- cloud::tests::unsubscribed_background_control_save_notifies_cloud_observer_once --exact
NEW-TESTS-CMD: cargo test --locked --profile ci -j 2 -p solidcraft-cloud -p solidcraft-ui-egui --lib -- cloud::tests:: tests::fake_provider_signed_out_refuses_like_a_signed_out_adapter tests::fake_provider_validates_and_round_trips_revisions tests::onedrive_reports_capabilities_and_refuses_operations_signed_out off_screen_tab_save_notifies_cloud_observer_once closed_tab_save_notifies_cloud_observer_once file_import_landing_notifies_cloud_observer_once
DONE e13b40d90d
