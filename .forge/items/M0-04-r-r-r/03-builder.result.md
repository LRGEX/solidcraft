Implemented the recovered 16-file cloud boundary patch on `forge/M0-04-r-r-r` and committed as `1915a38a31`.

What changed:
- Added Layer 0 `crates/cloud` (`solidcraft-cloud`) with provider-neutral `StorageProvider`, signed-out `OneDrive`, fake provider, and 3 unit tests.
- Added unconditional desktop `cloud` observer (`crates/ui-egui/src/cloud.rs`) and `cloud/tests.rs` covering active, background, closed/off-screen, save-all async/sync, programmatic save/open, linked/missing-link/failed open, and observer failure.
- Wired observer dispatch at save/open completion paths (`control.rs`, `save_job.rs`, `file_load.rs`, `lib.rs`), independent of `DocumentWatch`, off the UI thread.
- Retained the `linked_bodies: false` missing-link fixture correction and added `solidcraft-cloud` to `xtask/src/layers.rs` wasm selection.
- No `.forge` edits, no merge of the escalation branch; tree is clean.

Test results:
- `cargo test --locked --profile ci -j 2 -p solidcraft-ui-egui --lib -- file_load_ui_tests::file_import_landing_notifies_cloud_observer_once --exact`: 1 passed, 0 failed.
- Save regressions by exact name: `cloud::tests::unsubscribed_save_reaches_cloud_observer_once` and `cloud::tests::unsubscribed_background_control_save_notifies_cloud_observer_once`: 1 passed each.
- New tests: 3 passed (`solidcraft-cloud`) + 14 passed (`solidcraft-ui-egui`) = 17 passed, 0 failed.
- `cargo test ... -p solidcraft-ui-egui --lib -- save_job:: file_load:: control:: cloud:: control_job:: file_load_ui_tests::`: 324 passed, 5 ignored, 0 failed; filtered counts 35 + 57 + 122 + 11 + 25 + 79 = 329.
- `cargo test ... -p solidcraft-engine --lib -- an_assembly_file_links_a_part_file design_link:: component_link::`: 418 passed, 7 ignored, 0 failed.
- `cargo check --locked --profile ci -j 2 -p solidcraft --all-targets`: exit 0 (1 existing dead-code warning).
- `cargo test ... -p solidcraft-doc --lib a_closed_control_spline_design_saves_and_reopens_unchanged`: 1 passed.
- `cargo xtask layers`: exit 0; `cargo xtask skills`: exit 0.
- `cargo xtask wasm`: exit 1 — environment lacks `clang` required by existing dependency `rquickjs-sys`'s wasm build; failure occurs outside the changed crate. Direct `cargo check --locked --profile ci -j 2 -p solidcraft-cloud --target wasm32-unknown-unknown` exits 0, and `xtask/src/layers.rs` classifies `cloud` Layer 0 so `wasm_check` includes it.

## LESSONS PROPOSED
- `cargo xtask wasm` on this Windows host fails at `rquickjs-sys` because `clang` is not installed; direct wasm check of `solidcraft-cloud` succeeds.
- `cargo test --lib` first builds took 75m (ui-egui), 45m (engine), and 77m (doc) under `--profile ci -j 2`; budget long compilation windows accordingly.

REGRESSION: file_import_landing_notifies_cloud_observer_once
REGRESSION-CMD: cargo test --locked --profile ci -j 2 -p solidcraft-ui-egui --lib -- file_load_ui_tests::file_import_landing_notifies_cloud_observer_once --exact
NEW-TESTS-CMD: cargo test --locked --profile ci -j 2 -p solidcraft-cloud -p solidcraft-ui-egui --lib -- cloud::tests:: off_screen_tab_save_notifies_cloud_observer_once closed_tab_save_notifies_cloud_observer_once file_import_landing_notifies_cloud_observer_once onedrive_reports_capabilities_and_refuses_operations_signed_out fake_provider_validates_and_round_trips_revisions fake_provider_signed_out_refuses_like_a_signed_out_adapter
DONE 1915a38a31
