REJECT: Incomplete TEST-CMD coverage. Add `control_job::` and `file_load_ui_tests::` to the UI filters and `cargo xtask wasm` to the guards. The current commands miss background control saves, open-path importer tests and wasm compatibility.

The proposed `solidcraft-cloud` crate at Layer(0), with a signed-out OneDrive adapter behind the provider-neutral trait, is acceptable. Require an unsubscribed background control-save regression and report actual filtered test counts. Preserve the existing item scope.
