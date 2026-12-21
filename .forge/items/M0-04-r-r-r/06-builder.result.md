Implemented correction on top of `1915a38a31` as commit `266105f772`.

## What changed
- `crates/cloud/src/lib.rs`, deleted `crates/cloud/src/tests.rs` — inlined the 3 `solidcraft-cloud` unit tests into `#[cfg(test)] mod tests` inside `lib.rs` and removed the separate test-path file. The post-fix diff vs pre-fix `21e5c8048a` now has no test-path file under `crates/cloud/`, so fail-before will no longer create an incomplete `crates/cloud` workspace member. The only copied test files are under existing `crates/ui-egui` (`file_load_ui_tests.rs`, `cloud/tests.rs`), and the pre-fix `lib.rs` declares `file_load_ui_tests`; its `crate::cloud` reference should now produce the required `E0433: cannot find cloud in the crate root`.

## Test radius results
- `cargo test --locked --profile ci -j 2 -p solidcraft-cloud --lib`: 3 passed, 0 failed.
- Primary exact regression: 1 passed, 0 failed, 11416 filtered.
- `cloud::tests::unsubscribed_save_reaches_cloud_observer_once --exact`: 1 passed.
- `cloud::tests::unsubscribed_background_control_save_notifies_cloud_observer_once --exact`: 1 passed.
- NEW-TESTS-CMD: 3 + 14 = 17 passed, 0 failed (11403 filtered in UI binary).
- UI filter (`save_job:: file_load:: control:: cloud:: control_job:: file_load_ui_tests::`): 324 passed, 5 ignored, 0 failed, 11088 filtered.
- Engine filter: 418 passed, 7 ignored, 0 failed, 10583 filtered.
- `cargo check --locked --profile ci -j 2 -p solidcraft --all-targets`: exit 0 (1 existing dead-code warning).
- Doc spline test: 1 passed, 0 failed.
- `cargo xtask layers`: exit 0, 73 crates; output lists `solidcraft-cloud L0` and `solidcraft-ui-egui` depending on `cloud`.
- `cargo xtask skills`: exit 0.
- `cargo xtask wasm`: exit 1 at pre-existing `rquickjs-sys` build script (`clang` absent on host). Direct `cargo check --locked --profile ci -j 2 -p solidcraft-cloud --target wasm32-unknown-unknown`: exit 0.
- Tree clean outside `.forge`.

## Correction-round findings
- **Blocker (fail-before manifest error)**: fixed by removing `crates/cloud/src/tests.rs` and inlining tests in `lib.rs`; no test path under `crates/cloud` remains in the diff.
- **Minor (`FakeProvider::add_project` ignores `signed_out`)**: not changed — test-only helper, outside the blocker blast radius, and altering its public API would trigger another full dependent rebuild; documented as-is.
- **Minor (`cargo xtask wasm` host lacks `clang`)**: environment fact, not caused by this diff; `solidcraft-cloud` wasm check passes directly and `xtask layers` confirms its inclusion in the wasm guard.

## LESSONS PROPOSED
- New-crate tests should be inlined in `lib.rs`, not a separate `src/tests.rs`; the fail-before test-path copy otherwise creates a directory matched by `crates/*` without `Cargo.toml`.

REGRESSION: file_import_landing_notifies_cloud_observer_once
REGRESSION-CMD: cargo test --locked --profile ci -j 2 -p solidcraft-ui-egui --lib -- file_load_ui_tests::file_import_landing_notifies_cloud_observer_once --exact
NEW-TESTS-CMD: cargo test --locked --profile ci -j 2 -p solidcraft-cloud -p solidcraft-ui-egui --lib -- cloud::tests:: off_screen_tab_save_notifies_cloud_observer_once closed_tab_save_notifies_cloud_observer_once file_import_landing_notifies_cloud_observer_once onedrive_reports_capabilities_and_refuses_operations_signed_out fake_provider_validates_and_round_trips_revisions fake_provider_signed_out_refuses_like_a_signed_out_adapter
DONE 266105f772
