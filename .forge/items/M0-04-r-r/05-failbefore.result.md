# Fail-before (05) — 2026-12-19T01:19:04.283Z

Item: M0-04-r-r

command: cargo test --locked --profile ci -j 2 -p solidcraft-ui-egui --lib -- cloud::tests::unsubscribed_background_control_save_notifies_cloud_observer_once --exact
before commit: ca3490add3ca487b50a0597f82b1dd7a68383e5b
after commit: e13b40d90db856001433be0533f8eccf8b1ec286
copied test files: -
not copied (not a test file): crates/cloud/src/tests.rs, crates/ui-egui/src/cloud/tests.rs, crates/ui-egui/src/file_load_ui_tests.rs

verdict: test cannot fail (REGRESSION-CMD passed at the pre-fix commit ca3490ad)

## Before run (worktree at ca3490ad)
exit: 0
timed_out: false

### output (last 40 lines)
   Compiling serde_bytes v0.11.19
   Compiling solidcraft-engine v0.67.1 (C:\Users\n1a1b1\AppData\Local\Temp\forge-failbefore-TMcq8D\w\crates\engine)
   Compiling utf8-zero v0.8.1
   Compiling ureq v3.4.2
   Compiling resvg v0.50.0
   Compiling craft-script v0.67.1 (C:\Users\n1a1b1\AppData\Local\Temp\forge-failbefore-TMcq8D\w\crates\script)
   Compiling toml_edit v0.25.15+spec-1.1.0
   Compiling solidcraft-views v0.67.1 (C:\Users\n1a1b1\AppData\Local\Temp\forge-failbefore-TMcq8D\w\crates\views)
   Compiling solidcraft-feature-contact v0.67.1 (C:\Users\n1a1b1\AppData\Local\Temp\forge-failbefore-TMcq8D\w\crates\feature-contact)
   Compiling solidcraft-dynamics v0.67.1 (C:\Users\n1a1b1\AppData\Local\Temp\forge-failbefore-TMcq8D\w\crates\dynamics)
   Compiling solidcraft-bookmarks v0.67.1 (C:\Users\n1a1b1\AppData\Local\Temp\forge-failbefore-TMcq8D\w\crates\bookmarks)
   Compiling serde_path_to_error v0.1.20
   Compiling slotmap v1.1.1
   Compiling solidcraft-look v0.67.1 (C:\Users\n1a1b1\AppData\Local\Temp\forge-failbefore-TMcq8D\w\crates\look)
   Compiling solidcraft-viewport-egui v0.67.1 (C:\Users\n1a1b1\AppData\Local\Temp\forge-failbefore-TMcq8D\w\crates\viewport-egui)
   Compiling solidcraft-window-gpu v0.67.1 (C:\Users\n1a1b1\AppData\Local\Temp\forge-failbefore-TMcq8D\w\crates\window-gpu)
   Compiling solidcraft-ui-registry v0.67.1 (C:\Users\n1a1b1\AppData\Local\Temp\forge-failbefore-TMcq8D\w\crates\ui-registry)
   Compiling solidcraft-theme v0.67.1 (C:\Users\n1a1b1\AppData\Local\Temp\forge-failbefore-TMcq8D\w\crates\theme)
   Compiling solidcraft-ui-intent v0.67.1 (C:\Users\n1a1b1\AppData\Local\Temp\forge-failbefore-TMcq8D\w\crates\ui-intent)
   Compiling wasm-encoder v0.263.0
   Compiling solidcraft-space-mouse v0.67.1 (C:\Users\n1a1b1\AppData\Local\Temp\forge-failbefore-TMcq8D\w\crates\space-mouse)
   Compiling solidcraft-ui-kit v0.67.1 (C:\Users\n1a1b1\AppData\Local\Temp\forge-failbefore-TMcq8D\w\crates\ui-kit)
   Compiling solidcraft-engine-cam v0.67.1 (C:\Users\n1a1b1\AppData\Local\Temp\forge-failbefore-TMcq8D\w\crates\engine-cam)
   Compiling wast v263.0.0
   Compiling solidcraft-ui-egui v0.67.1 (C:\Users\n1a1b1\AppData\Local\Temp\forge-failbefore-TMcq8D\w\crates\ui-egui)
   Compiling thousands v0.2.0
   Compiling mintex v0.1.4
   Compiling pollster v1.0.1
   Compiling memmap2 v0.9.11
   Compiling fontdb v0.24.0
   Compiling eframe v0.37.0 (C:\Users\n1a1b1\AppData\Local\Temp\forge-failbefore-TMcq8D\w\vendor\egui\crates\eframe)
   Compiling dhat v0.3.3
   Compiling wat v1.263.0
   Compiling solidcraft-engine-app v0.67.1 (C:\Users\n1a1b1\AppData\Local\Temp\forge-failbefore-TMcq8D\w\crates\engine-app)
   Compiling solidcraft-gpu v0.67.1 (C:\Users\n1a1b1\AppData\Local\Temp\forge-failbefore-TMcq8D\w\crates\gpu)
   Compiling solidcraft-control-egui v0.67.1 (C:\Users\n1a1b1\AppData\Local\Temp\forge-failbefore-TMcq8D\w\crates\control-egui)
   Compiling solidcraft-ui-text-macros v0.67.1 (C:\Users\n1a1b1\AppData\Local\Temp\forge-failbefore-TMcq8D\w\crates\ui-text-macros)
   Compiling minisign-verify v0.3.0
    Finished `ci` profile [optimized + debuginfo] target(s) in 220m 14s
     Running unittests src\lib.rs (target\ci\deps\solidcraft_ui_egui-bf67cf1f0414d370.exe)

## NEW-TESTS-CMD run (worktree at ca3490ad)
command: cargo test --locked --profile ci -j 2 -p solidcraft-cloud -p solidcraft-ui-egui --lib -- cloud::tests:: tests::fake_provider_signed_out_refuses_like_a_signed_out_adapter tests::fake_provider_validates_and_round_trips_revisions tests::onedrive_reports_capabilities_and_refuses_operations_signed_out off_screen_tab_save_notifies_cloud_observer_once closed_tab_save_notifies_cloud_observer_once file_import_landing_notifies_cloud_observer_once
exit: 101
timed_out: false

### output (last 40 lines)
error: package ID specification `solidcraft-cloud` did not match any packages

help: a package with a similar name exists: `solidcraft-color`
