# Gate 1 request — item M0-02b (2026-12-18T08:46:05.638Z)

Ledger: .forge/ledger.md — read it together with this request.
Gate rules live in CLAUDE.md at the repo root.

## Input 1

### Investigator packet

ITEM / TIER
M0-02b — Measure the warm Windows rebuild using the preserved release cache · Tier 1 · KIND docs

SYMPTOM
MEASURED: `docs/cloud/windows-baseline.md:113-126` still reads "Warm-cache incremental rebuild / Blocked and not started", and Gate 2 (`06-gate2.decision.md`) directs a separate builder session using the preserved target. The item is a docs completion/measurement, not a code defect; I ran no build (builder-only measure). Preconditions verified read-only:
- Scratch source `E:\solidcraft-m0-02-r-src`: 19,517 files / 721,609,809 bytes; `apps\solidcraft\src\lib.rs` SHA-256 `f301cd30…` equals repo copy; `Cargo.lock` SHA-256 `b15aab46…` equals repo; mtime 02:07 (unmodified).
- Cache `E:\solidcraft-m0-02-r-target-cold`: 15,673,135,588 bytes / 7,320 files; `release\solidcraft.exe` 611,916,800 B SHA-256 `e310b305…`; `release\incremental\` empty (confirms compiler incremental disabled); release profile `lto="thin"`, `opt-level=3` (`Cargo.toml:349-355`).
- Host: E: free 18,220,515,328 B (17.0 GiB), C: free 29,691,826,176 B; free RAM 16,829,964 KB; no cargo/rustc/rust-lld/link/solidcraft process (only two cmd.exe harness processes).
- Repo HEAD `72cc5197b2`; `docs/cloud/windows-baseline.md` clean, only runner-owned `.forge/` untracked.
- CSV audit: `cold-monitor.csv` = 1,239 lines (header + **1,238 data rows**); rows with `proc_count>0` = **1,237 active samples**; final row `11:13:57,12955.1,0,0,0,` is post-exit. Peaks recomputed unchanged: WS 17,796,231,168 B @09:02:24 (5062.3 s); private 22,599,229,440 B @09:13:34 (5732.4 s).

ROOT CAUSE
MEASURED: M0-02-r's 4-hour cap could not hold cold 215m 42s + warm thin-LTO relink (~119m: cold final rustc `09:14:53–11:13:44` per `cold-monitor.csv` and doc:47-60), so the warm measurement was deferred per Gate 1/Gate 2 approvals. The remaining doc gaps are documentary: line 62 says "1,237 samples" without distinguishing 1,237 active samples from 1,238 CSV rows; lines 78-111 omit the `pwsh -File verify.ps1` / `compare.ps1` invocation lines; `comparison.json` body_count=3 is a `Normalize` array-unrolling artifact (doc's 1 body/9 features is correct); `monitor.ps1` final summary failed on `(Get-Content -Raw).Trim()` of the empty `cold-exit.txt`. No code fault.

INVESTIGATOR AGREEMENT
single investigator

PLAN + TEST RADIUS
- Keep cold artifacts untouched; put new scratch files in new dirs `E:\solidcraft-m0-02b\` (wrapper, logs, monitor CSV/summary, exit file) and `E:\solidcraft-m0-02b-state\`; reuse `CARGO_TARGET_DIR=E:\solidcraft-m0-02-r-target-cold` and `E:\solidcraft-m0-02-r-src`.
- Copy `verify.ps1`/`compare.ps1` unchanged for reuse; copy/fix `monitor.ps1` to `E:\solidcraft-m0-02b\monitor-warm.ps1`: null-safe exit-code read, summary written in `finally`, explicit root dir, 10 s samples. Wrapper `build-warm.cmd` uses identical flags (`set CARGO_BUILD_JOBS=2`, `set CARGO_INCREMENTAL=0`, `cargo build --release --locked --offline --target x86_64-pc-windows-msvc -p solidcraft --message-format=short`), logs to `warm-out.log`/`warm-err.log`, and captures exit with `set "RC=%ERRORLEVEL%"` then `> "E:\solidcraft-m0-02b\warm-exit.txt" echo %RC%` (not `echo %ERRORLEVEL%>file`, which parsed `0>` and wrote 0 bytes).
- Before build record `warm-start.txt`, launch hidden `Start-Process cmd.exe -ArgumentList '/d','/c','E:\solidcraft-m0-02b\build-warm.cmd' -WorkingDirectory 'E:\solidcraft-m0-02-r-src' -WindowStyle Hidden` (save root PID), start monitor, poll periodically through thin LTO; record exact timestamps, elapsed, exit status, peak WS/private, target bytes/files and E:/C: free after exit.
- Append one comment-only line at EOF of scratch `apps\solidcraft\src\lib.rs` (keeps line tables unchanged); record pre-edit hash; rebuild must show `Compiling solidcraft` (only app crate) + `Finished 'release' … in Xm Ys`, exe mtime/hash changes from `e310b305…`, `release\incremental\` stays empty. Then restore scratch lib.rs from pre-edit backup and verify SHA-256 `f301cd30…` equals pinned/repo (do not rebuild). Verification evidence also re-runs `verify.ps1` (first, port 28763; reopen, 28764, state `E:\solidcraft-m0-02b-state`) and `compare.ps1` with rebuilt exe; tokens remain memory-only. Record all commands verbatim.
- Edit only `docs/cloud/windows-baseline.md`: add warm-cache section labelled "warm-cache rebuild with compiler incremental compilation disabled", exact commands/exit/timings/memory/cache sizes/verification evidence; correct line 62 to "1,237 active samples (1,238 data rows; final row post-exit)"; document earlier `verify.ps1`/`compare.ps1` invocation commands without tokens; preserve all cold numbers/caches/user data.
- REGRESSION (KIND docs): NO test file — only `.md` paths; verification = `git diff --name-status -M` in builder result, expect `M docs/cloud/windows-baseline.md` (plus untracked runner `.forge/`). Existing suites: none required; docs-only, no Rust/test files touched.

ALTERNATIVES CONSIDERED
- One fresh cold+warm session: rejected — duplicates 3h36m cold work and exceeds the 4h builder cap (~5h35m total) and discards the preserved cache.
- Raise jobs / disable LTO / use `--profile profiling`: rejected — changes the measured release configuration and violates the item's reuse of cache, profile, flags and two-job limit; warm number would not represent release thin LTO.

RISK / BLAST RADIUS
Only `docs/cloud/windows-baseline.md` changes in-repo; cold measurements, scripts, state and user data are preserved outside the repo. Must not change: release profile/flags, job limit, cold artifact files, repo sources/`Cargo.lock`, existing target contents, user caches. Warm rebuild will replace `solidcraft.exe`/`.pdb` in the reused target (expected; record before/after hashes and sizes). Restoring scratch lib.rs after measurement leaves source pinned; binary corresponds to comment-only source. No runtime code behavior changes.

QUESTION FOR ARCHITECT
The original `verify.ps1`/`compare.ps1` PowerShell invocation lines were never logged (only scripts and port/path artifacts survive). Is it acceptable for the doc to record the equivalent `pwsh -NoProfile -File …` commands reconstructed from the scripts' mandatory parameters and preserved ports/paths, explicitly marked as reconstructed rather than shell history?

## LESSONS PROPOSED
- `car`go/`cold-monitor.csv` has 1,239 lines = header + 1,238 data rows; the final post-exit row has `proc_count=0`, so report 1,237 active samples. Evidence: `awk` over `/e/solidcraft-m0-02-r/cold-monitor.csv`.
- `E:\solidcraft-m0-02-r-target-cold\x86_64-pc-windows-msvc\release\incremental` exists but is empty with `CARGO_INCREMENTAL=0`; it is not evidence of compiler incremental artifacts.
- `monitor.ps1` failed its summary with "null-valued expression" because `(Get-Content -Raw).Trim()` receives `$null` from the 0-byte `cold-exit.txt`; make exit-code reads null-safe and write summaries in `finally`.

## Item

ITEM: M0-02b — Measure the warm Windows rebuild using the preserved release cache
TIER: 1
KIND: docs
USER-SPEC: .forge/cloud-spec.md M0 and M0-02-r Gate 2 follow-up
GATE-EFFORT: medium
SYMPTOM: The 215 min 42 s cold build left too little time for the warm rebuild in the same four-hour builder session.

Update only docs/cloud/windows-baseline.md. Read the accepted M0-02-r report and both decisions. Verify the pinned scratch source and existing E:/solidcraft-m0-02-r-target-cold before proceeding. Reuse that cache, toolchain, profile, flags and two-job limit. Do not run another cold build. Check free space and competing processes. Only the builder measures. Make a comment-only edit in the scratch app lib.rs, verify actual recompilation, and restore only that scratch edit afterwards. Monitor periodically through thin LTO. Record exact commands, exit status, elapsed time, peak memory, cache sizes and verification evidence. Label this a warm-cache rebuild with compiler incremental compilation disabled. Check the CSV and distinguish 1,237 active samples from 1,238 total rows. Document the earlier sample verification commands without tokens. Preserve the original measurements, caches and user data.

Follow AGENTS.md and CLAUDE.md. No upstream writes, external issues, PRs, Forge edits or pushes by roles.

---
Decision: reply with the decision line as exactly one of:
APPROVE (optionally followed by — <short note>)
REJECT: <reason>
ASK_USER: <question>
The runner writes .forge/items/M0-02b/02-gate1.decision.md from this reply.
A preamble may come before the decision line and notes may follow it, but output the decision line EXACTLY ONCE — a second, different decision line makes the decision unparseable. If you APPROVE a plan that changes the item's scope from item.md (re-scope), the notes MUST state the amended scope in full, starting with AMENDED SCOPE:
(the decision file number must match this request: 02)
