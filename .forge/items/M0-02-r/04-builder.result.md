## What changed
- Added `docs/cloud/windows-baseline.md` documenting M0-02-r: exact PowerShell/cmd commands, untouched pinned source archive `dbdaf90…` (tree `19369fcd…`), hardware/toolchain/preflight, isolated 2-job cold build, memory peaks, target bytes after exit, sample open/save/reopen comparison, and honest blockers.
- Commit: `4e408acb10` (`docs(cloud): record M0-02-r Windows cold baseline and launch verification`). Only that file is in the diff; repository sources, `Cargo.lock`, release profile, existing targets and user caches were untouched. Launch tokens were not logged.

## Measurements
- Cold build: `CARGO_TARGET_DIR=E:\solidcraft-m0-02-r-target-cold`, `CARGO_BUILD_JOBS=2`, `CARGO_INCREMENTAL=0`, `--release --locked --offline --target x86_64-pc-windows-msvc -p solidcraft`. Start 07:38:02; cargo finished 11:13:44 in `215m 42s` (3 h 35 min 42 s); process tree gone 11:13:57. Cargo printed `Finished` and produced `solidcraft.exe` (611,916,800 bytes); explicit exit-code file was empty due cmd `0>` redirection.
- Peak process-tree working set: 17,796,231,168 bytes at 09:02:24; peak private: 22,599,229,440 bytes at 09:13:34 (10 s sampling, 1,237 samples).
- Target after exit: 15,673,135,588 bytes / 7,320 files; E: free 18,221,776,896 bytes.
- Launch/save/reopen: isolated `--sample --control 28761` launch showed `Sample Plate`, 1 body (`Plate`), 9 timeline features; `file.save_as` wrote `sample-copy.sc` (61,647 bytes); reopen without `--sample` at `--control 28762` matched bodies, feature summary, timeline folders and parameters exactly (SHA-256 hashes recorded).

## Test radius
- KIND docs: no test file added; verified `git diff --cached --name-status -M` = `A docs/cloud/windows-baseline.md`; `git status --short` shows only runner-owned `.forge/` files. No suites affected.

## Blockers
- Warm-cache rebuild was not started: the 2-job cold build took 3 h 36 min (its final thin-LTO link alone ~1 h 59 min), leaving ~18 min of the 4-hour cap; the mandated identical release command after the comment-only app-crate edit would repeat a full thin-LTO link and cannot complete. Per Gate 1, jobs stayed at 2 and the scratch source was left unmodified.
- Raw artifacts remain outside the repo under `E:\solidcraft-m0-02-r\`, `E:\solidcraft-m0-02-r-state\`, `E:\solidcraft-m0-02-r-src\`, `E:\solidcraft-m0-02-r-target-cold\`.

## LESSONS PROPOSED
- A 2-job cold release thin-LTO build on this workstation takes 3 h 36 min and the warm relink another ~2 h; a 4-hour builder cap cannot hold both measurements.
- In cmd wrappers use `> file call echo %ERRORLEVEL%` or PowerShell `$LASTEXITCODE`; `echo %ERRORLEVEL%>file` writes nothing because `0>` is parsed as a handle redirect.

DONE 4e408acb10
