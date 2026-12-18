# Windows build and launch baseline

Measured for M0-02 on 2026-12-18 (+03:00) from a scratch archive of the pinned
release baseline `dbdaf90bae72c43232a34de54225f803f116dc90` (tree
`19369fcdc40b99cfafea40ff90b0b5240d3d9bf0`). The current Forge dev revision at
measurement time was `ac08cb909a83e9554571e2b2eb8ff13992852aaa`; the two differ
only in documentation, `.forge/` records and `.gitignore` of the earlier M0-01
pin. No repository source, `Cargo.lock`, user cache or repository `target` was
modified; the archive was extracted to `E:\solidcraft-m0-02-src` and built into
the fresh isolated target `E:\solidcraft-m0-02-target-cold`.

## Preflight

- Time: 2026-12-18 05:30 +03:00.
- Host: Windows 11 Pro 10.0.26300 build 26300; AMD Ryzen 9 3950X 16-Core /
  32 logical processors; 31.9 GiB (34,262,790,144 bytes) RAM.
- Toolchain: `rustc`/`cargo` 1.99.1 (`x86_64-pc-windows-msvc`, rust-toolchain
  `1.99.1`), Visual Studio Build Tools 18.11.2, PowerShell 7.6.11, Git
  2.55.0.windows.3. `cargo-xwin`, .NET SDK and WiX were not installed.
- Competing builds: `Get-CimInstance Win32_Process` showed no `cargo`, `rustc`,
  `rust-lld` or `xtask` build process before launch.
- Free space before the archive and target were created: E: 45,431,525,376
  bytes; C: 27,998,449,664 bytes.
- Isolation: no `tools/windows-*-smoke.ps1` script was run and no existing cache
  or repository `target` was deleted.

## Cold build

Command (run in `E:\solidcraft-m0-02-src`, cargo.exe started 05:34:19 +03:00):

```sh
CARGO_TARGET_DIR=E:\solidcraft-m0-02-target-cold CARGO_BUILD_JOBS=16 cargo build --release --locked --offline --target x86_64-pc-windows-msvc -p solidcraft --message-format=short
```

Compiler incremental compilation was not enabled: `profile.release` leaves
`incremental` at Cargo's release default (`false`) and `CARGO_INCREMENTAL` was
unset. Jobs were bounded to the 16 physical cores.

Status at 2026-12-18 06:26:24 +03:00: **cold build still running and not
completed.** Observed after 3,123.1 s (52 min 3 s) wall time:

- Peak process-tree working set: 20,798,083,072 bytes (~20.8 GB).
- Peak process-tree private bytes: 27,173,244,928 bytes (~27.2 GB).
- Target directory at 06:25:34: 12,309,710,050 bytes in 7,349 files; free space
  then E: 33,330,761,728 bytes, C: 13,187,149,824 bytes.
- Last active process: `rustc` (PID 38680) compiling the final `solidcraft`
  binary/linking; `solidcraft.exe` had not yet appeared in
  `x86_64-pc-windows-msvc\release`.

## Launch verification

Blocked: no `solidcraft.exe` was produced before the builder session limit, so
the local sample open/save/reopen check could not run.

## Warm-cache incremental rebuild

Blocked: the cold build did not finish, so the comment-only edit of a compiled
Rust file in the scratch source and rebuild could not be measured. No claim is
made about rebuild duration.

## Missing evidence and blockers

- Cold build wall-clock and exit code are missing: the build had not completed
  when the builder session timeout approached; it was stopped/left unfinished
  rather than reported as a successful build.
- No executable was available for launch, save, reopen, Windows window/GPU or
  installer/WiX measurements. `pwsh packaging/windows/package.ps1` was not run
  (.NET SDK/WiX absent); `cargo-xwin` was absent.
- The release build exceeds one builder session (~52 min and still linking with
  16 bounded jobs on this 16-core/32-thread, 31.9 GiB host); a later run needs a
  longer session or a pre-warmed isolated target.
