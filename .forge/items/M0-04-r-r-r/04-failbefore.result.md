# Fail-before (04) — 2026-12-19T06:38:21.983Z

Item: M0-04-r-r-r

command: cargo test --locked --profile ci -j 2 -p solidcraft-ui-egui --lib -- file_load_ui_tests::file_import_landing_notifies_cloud_observer_once --exact
before commit: 21e5c8048ac01a66b0e12da9cbed2b17bd0bb8e2
after commit: 1915a38a31b31b1e42b5aae1d0ace34230aef9fa
copied test files: crates/cloud/src/tests.rs, crates/ui-egui/src/cloud/tests.rs, crates/ui-egui/src/file_load_ui_tests.rs
not copied (not a test file): -

verdict: fail-before ok

## Before run (worktree at 21e5c804)
exit: 101
timed_out: false

### output (last 40 lines)
error: failed to load manifest for workspace member `C:\Users\n1a1b1\AppData\Local\Temp\forge-failbefore-shBCWz\w\crates\cloud`
referenced via `crates/*` by workspace at `C:\Users\n1a1b1\AppData\Local\Temp\forge-failbefore-shBCWz\w\Cargo.toml`

Caused by:
  failed to read `C:\Users\n1a1b1\AppData\Local\Temp\forge-failbefore-shBCWz\w\crates\cloud\Cargo.toml`

Caused by:
  The system cannot find the file specified. (os error 2)

## After run (builder commit 1915a38a)
exit: 0
timed_out: false

### output (last 40 lines)

running 1 test
test file_load_ui_tests::file_import_landing_notifies_cloud_observer_once ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 11416 filtered out; finished in 0.81s

    Finished `ci` profile [optimized + debuginfo] target(s) in 10.18s
     Running unittests src\lib.rs (target\ci\deps\solidcraft_ui_egui-65efe44f8bd41263.exe)

## NEW-TESTS-CMD run (worktree at 21e5c804)
command: cargo test --locked --profile ci -j 2 -p solidcraft-cloud -p solidcraft-ui-egui --lib -- cloud::tests:: off_screen_tab_save_notifies_cloud_observer_once closed_tab_save_notifies_cloud_observer_once file_import_landing_notifies_cloud_observer_once onedrive_reports_capabilities_and_refuses_operations_signed_out fake_provider_validates_and_round_trips_revisions fake_provider_signed_out_refuses_like_a_signed_out_adapter
exit: 101
timed_out: false

### output (last 40 lines)
error: failed to load manifest for workspace member `C:\Users\n1a1b1\AppData\Local\Temp\forge-failbefore-shBCWz\w\crates\cloud`
referenced via `crates/*` by workspace at `C:\Users\n1a1b1\AppData\Local\Temp\forge-failbefore-shBCWz\w\Cargo.toml`

Caused by:
  failed to read `C:\Users\n1a1b1\AppData\Local\Temp\forge-failbefore-shBCWz\w\crates\cloud\Cargo.toml`

Caused by:
  The system cannot find the file specified. (os error 2)
