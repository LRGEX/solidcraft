# Windows build and launch baseline

Measured for M0-02-r on 2026-12-18 (+03:00) from an untouched archive of the pinned
release baseline `dbdaf90bae72c43232a34de54225f803f116dc90` (tree
`19369fcdc40b99cfafea40ff90b0b5240d3d9bf0`). The Forge dev revision at
measurement time was `1424da0ec46152bd3db07bbadda38b61e539aae4`. The repository
sources, `Cargo.lock`, release profile, existing targets and user caches were not
modified or deleted. Only this document is committed. The warm-cache rebuild
follow-up (M0-02b, 2026-12-18 +03:00) reused the same pinned source, toolchain,
release profile and target cache.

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
  `E:\solidcraft-m0-02-r\monitor.ps1`; 1,237 active samples out of 1,238 data
  rows (1,239 lines including the header; the final row
  `2026-12-18 11:13:57,12955.1,0,0,0,` is post-exit with `proc_count=0`), log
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
run. The original PowerShell invocation lines were not logged; the following
reconstructed equivalents use the scripts' mandatory parameters and the
preserved ports, state root and copy path (tokens stayed in memory):

```powershell
pwsh -NoProfile -File 'E:\solidcraft-m0-02-r\verify.ps1' -Exe 'E:\solidcraft-m0-02-r-target-cold\x86_64-pc-windows-msvc\release\solidcraft.exe' -Port 28761 -StateRoot 'E:\solidcraft-m0-02-r-state' -Phase first -CopyPath 'E:\solidcraft-m0-02-r-state\sample-copy.sc'
pwsh -NoProfile -File 'E:\solidcraft-m0-02-r\verify.ps1' -Exe 'E:\solidcraft-m0-02-r-target-cold\x86_64-pc-windows-msvc\release\solidcraft.exe' -Port 28762 -StateRoot 'E:\solidcraft-m0-02-r-state' -Phase reopen -CopyPath 'E:\solidcraft-m0-02-r-state\sample-copy.sc'
pwsh -NoProfile -File 'E:\solidcraft-m0-02-r\compare.ps1' -StateRoot 'E:\solidcraft-m0-02-r-state'
```

Child environment: `SOLIDCRAFT_SETTINGS_DIR=E:\solidcraft-m0-02-r-state\settings`,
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

## Warm-cache rebuild with compiler incremental compilation disabled

Measured for M0-02b on 2026-12-18 (+03:00), reusing the pinned scratch source
`E:\solidcraft-m0-02-r-src` and preserved release cache
`E:\solidcraft-m0-02-r-target-cold` from the cold build; no cold build was run
again. Preconditions verified before starting: scratch source 19,517 files /
721,609,809 bytes; `apps\solidcraft\src\lib.rs` SHA-256
`F301CD30C25FE0D965A1CA91D71B396C00AF2384E4591C8D874C7AF1B6455848` equal to
the repository copy; `Cargo.lock` SHA-256
`B15AAB4607131DF84751403871D5F6C72420E47D00FF4272680D0A3C57BF7A30` equal to
the repository copy. Target before the rebuild: 7,320 files / 15,673,135,588
bytes, `release\solidcraft.exe` 611,916,800 bytes SHA-256
`E310B30500A30A401A65C20E1DBC38903816D26E427568C0050297C8BB3A615E`,
`release\incremental\` empty. Preflight at 11:47:01–11:47:09 +03:00: E: free
18,220,417,024 bytes; C: free 29,690,941,440 bytes; free physical RAM
16,760,900 KB; no `cargo`, `rustc`, `rust-lld`, `link` or `solidcraft` process
(only two `cmd.exe` harness processes).

The scratch edit was applied before the timed build: one comment-only line
appended to `E:\solidcraft-m0-02-r-src\apps\solidcraft\src\lib.rs`,
`// M0-02b warm-cache rebuild measurement comment-only edit` (pre-edit backup
`E:\solidcraft-m0-02b\lib.rs.pre-edit`; edited file 228,201 bytes SHA-256
`E547BB74F1CA152E2603E4E01D81B6650974369C65F2BBF9BF9D75E2F26ADCA3`).
After the build only that scratch edit was restored from the backup, returning
SHA-256 `F301CD30…` (228,141 bytes), equal to the repository copy; the restored
source was not rebuilt.

Build wrapper `E:\solidcraft-m0-02b\build-warm.cmd`, launched from PowerShell
and monitored by `E:\solidcraft-m0-02b\monitor-warm.ps1` (10 s samples, null-safe
exit read, summary written in `finally`):

```powershell
$p = Start-Process cmd.exe -ArgumentList '/d','/c','E:\solidcraft-m0-02b\build-warm.cmd' -WorkingDirectory 'E:\solidcraft-m0-02-r-src' -WindowStyle Hidden -PassThru
$m = Start-Process pwsh.exe -ArgumentList '-NoProfile','-File','E:\solidcraft-m0-02b\monitor-warm.ps1','-Name','warm','-RootPid',$p.Id -WindowStyle Hidden -PassThru -RedirectStandardOutput 'E:\solidcraft-m0-02b\warm-monitor-out.log' -RedirectStandardError 'E:\solidcraft-m0-02b\warm-monitor-err.log'
```

```bat
cd /d E:\solidcraft-m0-02-r-src
set CARGO_TARGET_DIR=E:\solidcraft-m0-02-r-target-cold
set CARGO_BUILD_JOBS=2
set CARGO_INCREMENTAL=0
cargo build --release --locked --offline --target x86_64-pc-windows-msvc -p solidcraft --message-format=short > "E:\solidcraft-m0-02b\warm-out.log" 2> "E:\solidcraft-m0-02b\warm-err.log"
set "RC=%ERRORLEVEL%"
> "E:\solidcraft-m0-02b\warm-exit.txt" echo %RC%
```

- Start: 2026-12-18 11:47:58 +03:00. Cargo printed
  `Compiling solidcraft v0.67.1 (E:\solidcraft-m0-02-r-src\apps\solidcraft)`
  (only the app crate), the existing `space_mouse.rs:415:8` warning, and
  `Finished 'release' profile [optimized + debuginfo] target(s) in 113m 48s`
  (6,828 s = 1 h 53 min 48 s) at 13:41:46. Explicit exit code: `0`
  (`E:\solidcraft-m0-02b\warm-exit.txt`). The process tree was gone at
  13:41:57; monitor elapsed 6,839.7 s.
- The final binary `rustc` invocation ran with `--crate-type bin -C opt-level=3
  -C lto=thin -C codegen-units=16 -C debuginfo=line-tables-only`; monitor rows
  show `rustc.exe:21348` compiling the app lib from 11:48:41 to 11:49:02 and
  `rustc.exe:49856` (thin LTO binary) from 11:49:12 through 13:41:46, with
  `link.exe:51256` visible 13:41:25–13:41:36.
- Memory (monitor `E:\solidcraft-m0-02b\warm-monitor.csv`: 657 lines = header +
  656 data rows; 655 active samples with `proc_count>0`; final row
  `2026-12-18 13:41:57,6839.3,0,0,0,` is post-exit):
  - Peak process-tree working set: 10,731,851,776 bytes (~9.996 GiB) at
    12:06:46 (1,128.9 s elapsed).
  - Peak process-tree private bytes: 10,788,581,376 bytes (~10.05 GiB) at
    12:06:46 (1,128.9 s elapsed).
- Target cache after all build processes exited: 7,320 files /
  15,673,119,219 bytes (16,369 bytes smaller than before; same file count).
  `x86_64-pc-windows-msvc\release\incremental\` remains empty (compiler
  incremental compilation disabled). `release\solidcraft.exe` is 611,916,800
  bytes, mtime 13:41:43, SHA-256
  `37ECCF3F61A477A706929E007AD841320591E2F04FCD1DA1CC6A3A7588A990CA`;
  `release\solidcraft.pdb` is 1,612,861,440 bytes, mtime 13:41:44. Free space
  after exit: E: 18,213,806,080 bytes; C: 29,852,176,384 bytes; free physical
  RAM 17,451,044 KB.

Warm verification reused `E:\solidcraft-m0-02b\verify.ps1` and
`E:\solidcraft-m0-02b\compare.ps1` with the rebuilt executable and isolated
state `E:\solidcraft-m0-02b-state` (tokens kept in memory, never logged):

```powershell
pwsh -NoProfile -File 'E:\solidcraft-m0-02b\verify.ps1' -Exe 'E:\solidcraft-m0-02-r-target-cold\x86_64-pc-windows-msvc\release\solidcraft.exe' -Port 28763 -StateRoot 'E:\solidcraft-m0-02b-state' -Phase first -CopyPath 'E:\solidcraft-m0-02b-state\sample-copy.sc'
pwsh -NoProfile -File 'E:\solidcraft-m0-02b\verify.ps1' -Exe 'E:\solidcraft-m0-02-r-target-cold\x86_64-pc-windows-msvc\release\solidcraft.exe' -Port 28764 -StateRoot 'E:\solidcraft-m0-02b-state' -Phase reopen -CopyPath 'E:\solidcraft-m0-02b-state\sample-copy.sc'
pwsh -NoProfile -File 'E:\solidcraft-m0-02b\compare.ps1' -StateRoot 'E:\solidcraft-m0-02b-state'
```

- First launch (unchanged script SHA-256 `AC5CDFC1…`) printed
  `OK phase=first exit=0 bodies=1 features=9`, exit 0; `file.save_as` wrote
  `sample-copy.sc` (61,646 bytes).
- Reopen printed `OK phase=reopen exit=0 bodies=1 features=9`, exit 0. For this
  phase the scratch `verify.ps1` added only a 1,500 ms settle after the control
  port opened, because the unchanged script's first `document.list` raced the
  starting screen that opens the design on its second frame; the cold run had
  won that race. `compare.ps1` is byte-identical to the cold script
  (`C9B99AEB…`).
- Compare printed
  `COMPARE OK bodies=3 features=9 bodiesSha=e6680fddafcc5b857c613db423371f9c86a607433be65235378988141f8c9d5b timelineSha=f6429e7b4f9c15af47bf780f6d12e8806ea595adf624298e7ea46f2fa79d462f`,
  exit 0. Raw `first-inspect.json` and `reopen-inspect.json` each hold 1 body
  (`Plate`) and 9 timeline features, with 0 folders and 5 parameters; the
  `body_count=3` in `comparison.json` is the known PowerShell array-unrolling
  artifact.

## Missing evidence and blockers

- The warm-cache rebuild is measured above; no warm measurement blocker remains.
- No installer/WiX/.NET SDK or `cargo-xwin` measurement was performed;
  `cargo-xwin` and .NET SDK remain absent.
- The scratch edit to `apps\solidcraft\src\lib.rs` was restored and verified;
  no repository source, `Cargo.lock`, release profile, user cache or cold
  measurement outside the recorded rebuilt `solidcraft.exe`/`.pdb` in the
  preserved scratch target was modified. Launch tokens were not logged.

## Raw measurement artifacts (outside the repository)

`E:\solidcraft-m0-02-r\` (`cold-monitor.csv`, `cold-err.log`, `cold-out.log`,
`cold-start.txt`, `cold-root.pid`, `build-cold.cmd`, `monitor.ps1`,
`verify.ps1`, `compare.ps1`); `E:\solidcraft-m0-02-r-state\`
(`first-*.json`, `reopen-*.json`, `comparison.json`, `sample-copy.sc`,
stderr/stdout logs); `E:\solidcraft-m0-02-r-src\`;
`E:\solidcraft-m0-02-r-target-cold\`; and the warm follow-up
`E:\solidcraft-m0-02b\` (`warm-monitor.csv`, `warm-summary.txt`,
`warm-exit.txt`, `warm-start.txt`, `warm-root.pid`, `build-warm.cmd`,
`monitor-warm.ps1`, `verify.ps1` and `verify.ps1.orig`, `compare.ps1`,
`warm-out.log`, `warm-err.log`, `lib.rs.pre-edit`) and
`E:\solidcraft-m0-02b-state\` (`first-*.json`, `reopen-*.json`,
`comparison.json`, `sample-copy.sc`, stderr/stdout logs).

## New PC, 2026-12-24

AMD Ryzen 9 9950X3D2 (16 cores, 32 threads), 64 GB RAM at 6000 MT/s. Clean release builds with up to 32 jobs
and a load that adapts to the CPU temperature:

| Version | Time | Highest CPU | Lowest free RAM |
|---|---|---|---|
| 0.67.1 | 1,944 s (32 min 24 s) | 90.4 C | 9.4 GB |
| 0.71.0 | 2,387 s (39 min 47 s) | 93.5 C | 10 GB |

The final `rustc` run used up to 34.5 GB RAM. The 0.71.0 app started, saved the sample, reopened it and exited 0.
Body and timeline checksums equal those recorded above.
