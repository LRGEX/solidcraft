## What changed
- Updated only `docs/cloud/windows-baseline.md`; committed as `42ec1ea8eb` (`docs(cloud): measure warm-cache Windows release rebuild`).
- Added the M0-02b warm-cache rebuild section labelled "warm-cache rebuild with compiler incremental compilation disabled", with exact commands, exit status, elapsed time, memory peaks, cache sizes, rebuilt executable hash, and verification evidence.
- Corrected the cold CSV audit to 1,237 active samples out of 1,238 data rows (1,239 lines including header; final row post-exit).
- Documented reconstructed cold `verify.ps1`/`compare.ps1` commands and actual warm commands without tokens.
- Recorded that the scratch `verify.ps1` needed only a 1,500 ms settle for the reopen phase because its first `document.list` raced the starting screen; `compare.ps1` remained byte-identical.

## Measurement summary
- Build: start 2026-12-18 11:47:58 +03:00; `Finished 'release' profile ... in 113m 48s` (6,828 s) at 13:41:46; explicit exit code 0; monitor elapsed 6,839.7 s.
- Recompiled only `solidcraft v0.67.1`; final binary `rustc` confirmed `-C lto=thin -C opt-level=3 -C codegen-units=16 -C debuginfo=line-tables-only`.
- Monitor: 656 data rows / 655 active samples; peak WS 10,731,851,776 bytes and private 10,788,581,376 bytes at 12:06:46.
- Target after exit: 7,320 files / 15,673,119,219 bytes; `release\incremental\` empty; `solidcraft.exe` 611,916,800 bytes SHA-256 `37ECCF3F…`.
- Verification: first `OK phase=first exit=0 bodies=1 features=9`, reopen `OK phase=reopen exit=0 bodies=1 features=9`, compare `COMPARE OK bodies=3 features=9` (raw snapshots 1 body / 9 features; known PowerShell array-unrolling artifact).
- Restored scratch `lib.rs` verified SHA-256 `F301CD30…` equal to repo; scratch source back to 19,517 files / 721,609,809 bytes; no leftover build/app processes.

## Test radius
- KIND docs: no test file added and no regression suite required. Verified `git diff --name-status -M` = `M docs/cloud/windows-baseline.md`; no non-doc files changed. Working tree clean aside from runner-owned untracked `.forge/` files.

## LESSONS PROPOSED
- Warm release thin-LTO relink still takes ~1 h 54 min with `CARGO_BUILD_JOBS=2` even when only the app crate recompiles; plan a full builder session for warm release measurements.
- `verify.ps1` can observe the starting screen's initial `Untitled` design if `document.list` runs before the second startup frame; a short settle or readiness poll avoids the race.

DONE 42ec1ea8eb
