# Windows build and launch baseline

Measured for M0-02-r on 2026-12-18 (+03:00) from an untouched archive of the pinned
release baseline `dbdaf90bae72c43232a34de54225f803f116dc90` (tree
`19369fcdc40b99cfafea40ff90b0b5240d3d9bf0`). The Forge dev revision at
measurement time was `1424da0ec46152bd3db07bbadda38b61e539aae4`. The repository
sources, `Cargo.lock`, release profile, existing targets and user caches were not
modified or deleted. Only this document is committed.

## Preflight

- Time: 2026-12-18 07:35:04 +03:00.
- Host: Windows 11 Pro 10.0.26300 build 26300; AMD Ryzen 9 3950X 16-Core / 32
  logical processors; 34,262,790,144 bytes (31.9 GiB) RAM; NVIDIA GeForce RTX
  5060 Ti (DX12, MSAA 4x reported by the launched app).
- Toolchain: `rustc` 1.99.1 (58cf8f9c3 2026-10-13), `cargo` 1.99.1
  (5f94df478 2026-08-27) at `C:\Users\n1a1b1\.cargo\bin\`, target
  `x86_64-pc-windows-msvc`, PowerShell 7.6.11, Git 2.55.0.windows.3.
- Competing builds: `Get-CimInstance Win32_Process` showed no `cargo`, `rustc`,
  `rust-lld`, `xtask` or `solidcraft` process.
- Free space: E: 32,424,431,616 bytes; C: 28,602,695,680 bytes. Free physical
  RAM: 18,729,517,056 bytes.
- Source archive (fresh, untouched): PowerShell command

  ```powershell
  git archive --format=zip --output='E:/solidcraft-m0-02-r-src.zip' dbdaf90bae72c43232a34de54225f803f116dc90
  Expand-Archive -Path 'E:\solidcraft-m0-02-r-src.zip' -DestinationPath 'E:\solidcraft-m0-02-r-src' -Force
  ```

  The zip is 298,301,680 bytes; extraction gave 19,517 files (matching
  `git ls-tree -r --name-only dbdaf90bae72c43232a34de54225f803f116dc90`) and
  721,609,809 bytes. `Cargo.lock` SHA-256 matches the repository copy
  (`B15AAB4607131DF84751403871D5F6C72420E47D00FF4272680D0A3C57BF7A30`).

## Cold build

Build wrapper `E:\solidcraft-m0-02-r\build-cold.cmd`, launched from PowerShell
with `Start-Process cmd.exe -ArgumentList '/d','/c','E:\solidcraft-m0-02-r\build-cold.cmd' -WorkingDirectory 'E:\solidcraft-m0-02-r-src' -WindowStyle Hidden`
and stdout/stderr/status redirected to `E:\solidcraft-m0-02-r\cold-*.log`:

```bat
cd /d E:\solidcraft-m0-02-r-src
set CARGO_TARGET_DIR=E:\solidcraft-m0-02-r-target-cold
set CARGO_BUILD_JOBS=2
set CARGO_INCREMENTAL=0
cargo build --release --locked --offline --target x86_64-pc-windows-msvc -p solidcraft --message-format=short
```

- Start: 2026-12-18 07:38:02 +03:00.
- End: 2026-12-18 11:13:44 +03:00; cargo printed
  `Finished 'release' profile [optimized + debuginfo] target(s) in 215m 42s`
  (12,942 s = 3 h 35 min 42 s). The process tree was gone at 11:13:57;
  monitor elapsed 12,955.1 s.
- Exit code note: the wrapper's `echo %ERRORLEVEL%> cold-exit.txt` produced an
  empty file (cmd parsed `0>` as a handle redirection); no explicit numeric exit
  code was captured. Cargo's `Finished` line, the 611,916,800-byte
  `x86_64-pc-windows-msvc\release\solidcraft.exe`, and successful launch/save/
  reopen below establish success.
- Thin-LTO final `rustc` ran from 09:14:53 to 11:13:44 (following the 97 min
  dependency/app compilation phase), then `link.exe` wrote the executable.
- Memory (process-tree sum sampled every 10 s by
  `E:\solidcraft-m0-02-r\monitor.ps1`, 1,237 samples, log
  `E:\solidcraft-m0-02-r\cold-monitor.csv`):
  - Peak process-tree working set: 17,796,231,168 bytes (~16.58 GiB) at
    09:02:24 (5,062.3 s elapsed), during `rustc` compilation of
    `solidcraft-engine-app` and `eframe` with `CARGO_BUILD_JOBS=2`.
  - Peak process-tree private bytes: 22,599,229,440 bytes (~21.05 GiB) at
    09:13:34.
- Target bytes after all build processes exited: 15,673,135,588 bytes in 7,320
  files under `E:\solidcraft-m0-02-r-target-cold`; E: free 18,221,776,896
  bytes, C: free 29,709,447,168 bytes. Raw build log:
  `E:\solidcraft-m0-02-r\cold-err.log` (last lines only warnings:
  "space_mouse.rs:415:8: warning: method record_all is never used").
- Release profile was kept intact (`opt-level=3`, `lto="thin"`,
  `codegen-units=16`, `debug="line-tables-only"`); compiler incremental
  compilation was disabled (`CARGO_INCREMENTAL=0`, profile default false).

## Launch, save and reopen verification

Used only the built executable and `System.Diagnostics.ProcessStartInfo`
(`UseShellExecute=false`, isolated child environment) from
`E:\solidcraft-m0-02-r\verify.ps1`; no `tools/windows-*-smoke.ps1` script was
run. Child environment: `SOLIDCRAFT_SETTINGS_DIR=E:\solidcraft-m0-02-r-state\settings`,
`SOLIDCRAFT_RECOVERY_DIR=...\recovery`, `SOLIDCRAFT_CRASH_DIR=...\crash`,
`SOLIDCRAFT_CONTROL_DIR=...\control`, `SOLIDCRAFT_WATCHDOG=0`,
`LOCALAPPDATA=...\localappdata`, `APPDATA=...\appdata`, and a fresh random
64-hex `SOLIDCRAFT_CONTROL_TOKEN` kept in memory (never written to logs).

1. First launch: `solidcraft.exe --sample --control 28761`. Control calls:
   `engine.execute {"command":"document.list","params":{}}` returned one active
   design named `Sample Plate`, path null, dirty false;
   `document.inspect {"timeline":"summary","bodies":true}` returned one body
   (`Plate`, feature 2, visible true), 9 timeline summary features (ids 1–9),
   and parameters. `engine.execute {"command":"file.save_as","params":{"path":"E:\\solidcraft-m0-02-r-state\\sample-copy.sc"}}`
   returned ok, bytes 61647, name `sample-copy`; a second `document.list`
   confirmed path `E:\solidcraft-m0-02-r-state\sample-copy.sc`, dirty false.
   `app.quit {"ask":false}` returned `quitting: true`; process exited 0
   (stdout/stderr in `E:\solidcraft-m0-02-r-state\first-*.log`).
2. Reopen launch: `solidcraft.exe --control 28762 E:\solidcraft-m0-02-r-state\sample-copy.sc`
   (no `--sample`). `document.list` returned active design `sample-copy` at the
   saved path, dirty false; `document.inspect` captured the same shape;
   `app.quit {"ask":false}` returned `quitting: true`, process exited 0.
3. Comparison (`E:\solidcraft-m0-02-r\compare.ps1`, results in
   `E:\solidcraft-m0-02-r-state\comparison.json`): bodies arrays equal (1 body,
   `Plate`), timeline summary arrays equal (9 features: Base, Extrude1,
   Fillet1, Holes, Holes, Boss, Boss, Bore, Bore), timeline_folders and
   parameters equal. SHA-256 of canonical JSON: bodies
   `e6680fddafcc5b857c613db423371f9c86a607433be65235378988141f8c9d5b`,
   timeline
   `f6429e7b4f9c15af47bf780f6d12e8806ea595adf624298e7ea46f2fa79d462f`.
   Saved copy: 61,647 bytes.

## Warm-cache incremental rebuild

Blocked and not started. The cold thin-LTO final link alone took from 09:14:53
to 11:13:44 (~1 h 59 min) with the mandated `CARGO_BUILD_JOBS=2`; after the cold
build and launch checks finished, the four-hour builder limit was ~18 minutes
away. Applying the comment-only edit to
`E:\solidcraft-m0-02-r-src\apps\solidcraft\src\lib.rs` and rerunning the
identical release command would recompile `solidcraft` and repeat the full
thin-LTO link, which cannot finish in the remaining session. Per Gate 1 the
build stayed at two jobs and no parallelism was raised; the scratch source was
left unmodified.

## Missing evidence and blockers

- Warm-cache rebuild wall-clock, memory peak and exit code are missing: see
  above; the four-hour builder session cannot hold a 2-job cold build
  (~3 h 36 min) plus a 2-job warm release thin-LTO relink (~2 h).
- No installer/WiX/.NET SDK or `cargo-xwin` measurement was performed;
  `cargo-xwin` and .NET SDK remain absent.
- No source, `Cargo.lock`, release profile, repository `target`, existing target
  or user cache was modified or deleted; launch tokens were not logged.

## Raw measurement artifacts (outside the repository)

`E:\solidcraft-m0-02-r\` (`cold-monitor.csv`, `cold-err.log`, `cold-out.log`,
`cold-start.txt`, `cold-root.pid`, `build-cold.cmd`, `monitor.ps1`,
`verify.ps1`, `compare.ps1`); `E:\solidcraft-m0-02-r-state\`
(`first-*.json`, `reopen-*.json`, `comparison.json`, `sample-copy.sc`,
stderr/stdout logs); `E:\solidcraft-m0-02-r-src\`; and
`E:\solidcraft-m0-02-r-target-cold\`.
