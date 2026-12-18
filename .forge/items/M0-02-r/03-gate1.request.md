# Gate 1 request — item M0-02-r (2026-12-18T04:33:03.762Z)

Ledger: .forge/ledger.md — read it together with this request.
Gate rules live in CLAUDE.md at the repo root.

## Input 1

### Investigator packet

ITEM / TIER
M0-02-r — Measure a complete Windows build, warm rebuild and sample save and reopen · Tier 1 · KIND: docs

SYMPTOM
Observed without compiling (per assignment): `ls docs/cloud` lists only `fork-baseline.md`; `windows-baseline.md` is absent. Preserved prior cold target `E:\solidcraft-m0-02-target-cold` is 13,214,256,677 bytes / 7,410 files and `Test-Path ...\solidcraft.exe` is `False`. Preflight MEASURED: E: free 32,424,546,304 bytes (30.20 GiB), C: free 28,154,609,664 bytes (26.22 GiB), 17.32 GiB free physical RAM, no `cargo`/`rustc`/`rust-lld`/`xtask` process running. Not reproduced by compiling: investigator must not compile.

ROOT CAUSE
The deliverable was never produced; the prior attempt was interrupted before the final thin-LTO link. MEASURED: `.forge/items/M0-02/state.json:74` records `kill builder 03: timeout (3600 s)`; `.forge/items/M0-02/06-builder.result.md` records a second 2,538.4 s phase after ~95 min total with no `solidcraft.exe`; `.forge/items/M0-02/05-auditor.result.md` rejects the missing cold completion, launch/save/reopen and warm-rebuild evidence. Toolchain is present (`rustc`/`cargo` 1.99.1, `x86_64-pc-windows-msvc`); release profile is `opt-level=3`, `lto="thin"`, `codegen-units=16`, debug line-tables only, and `incremental` unset (`Cargo.toml:349-355`). Pinned source `dbdaf90bae72c43232a34de54225f803f116dc90` resolves locally (tree `19369fcdc40b99cfafea40ff90b0b5240d3d9bf0`); current dev HEAD is `1424da0ec46152bd3db07bbadda38b61e539aae4`.

INVESTIGATOR AGREEMENT
single investigator

PLAN + TEST RADIUS
- Preflight: wait until no competing `cargo`/`rustc`/`xtask ci` process; record time, load, free RAM, E:/C: free bytes. Do not delete any old target, cache or repo `target`. Extract an untouched fresh archive: `git archive --format=zip --output=E:\solidcraft-m0-02-r-src.zip dbdaf90bae72c43232a34de54225f803f116dc90`, then `Expand-Archive ... -DestinationPath E:\solidcraft-m0-02-r-src`; use fresh target `E:\solidcraft-m0-02-r-target-cold`.
- Cold build from `E:\solidcraft-m0-02-r-src` in PowerShell with `$env:CARGO_TARGET_DIR='E:\solidcraft-m0-02-r-target-cold'; $env:CARGO_BUILD_JOBS='2'; $env:CARGO_INCREMENTAL='0'; cargo build --release --locked --offline --target x86_64-pc-windows-msvc -p solidcraft --message-format=short`. Poll every 30–60 s through thin LTO; record exact start/end, exit code, peak process-tree working set and private bytes, and target bytes/files after process exit. Retain poll logs under E: scratch, not the repo.
- Launch/save/reopen on the built exe using `System.Diagnostics.ProcessStartInfo` (`UseShellExecute=false`), isolated child env (`SOLIDCRAFT_SETTINGS_DIR`, `SOLIDCRAFT_RECOVERY_DIR`, `SOLIDCRAFT_CRASH_DIR`, `SOLIDCRAFT_CONTROL_DIR`, scratch `LOCALAPPDATA`, `SOLIDCRAFT_WATCHDOG=0`) and a fresh `--control` port with a generated `SOLIDCRAFT_CONTROL_TOKEN` kept in memory and never logged. Call `document.list` (expect `Sample Plate`), capture `document.inspect {"timeline":"summary","bodies":true}`, `file.save_as {"path":"E:\\solidcraft-m0-02-r-state\\sample-copy.sc"}`, quit with `app.quit`, relaunch with the copy path, and compare body data plus feature `id`/`name`/`type`/errors/warnings (ignore timings/document IDs). Never use `tools/windows-*-smoke.ps1` (measured `Remove-Item` of real `%APPDATA%` at `windows-startup-smoke.ps1:35,39,172,174` and `windows-resize-smoke.ps1:119,121`).
- Warm-cache rebuild: append a comment line to `E:\solidcraft-m0-02-r-src\apps\solidcraft\src\lib.rs` only (record path/diff), rerun the identical build command/target, confirm Cargo recompiles `solidcraft`, and record elapsed time, exit code, peak process-tree memory, target bytes/files after exit and exe size. Record that release incremental compilation is disabled.
- Write only `docs/cloud/windows-baseline.md` with exact PowerShell commands, hardware/toolchain, preflight, cold and warm timings, memory peaks, cache/target bytes after exit, launch/save/reopen comparison, and any blocker. REGRESSION: NO test file — KIND: docs; verification `git diff --name-status -M` must show only `A	docs/cloud/windows-baseline.md` and `git status --short`/untracked check clean outside runner files. Existing suites: none affected; no tests required.

ALTERNATIVES CONSIDERED
- Reuse `E:\solidcraft-m0-02-src` and the preserved `-target-cold`: rejected by the rerun requirement for an untouched archive and fresh isolated E: target, and it would not be a clean cold measurement.
- Raise jobs or change the release profile for speed: rejected because the item mandates 2 jobs and keeping the release thin-LTO profile intact; prior 16-job run peaked ~27.2 GB private and was still unfinished.

RISK / BLAST RADIUS
HYPOTHESIS: 2-job cold compilation may be much slower than the prior 16-job ~95-minute unfinished run and could approach the new 4-hour cap. E: has 30.20 GiB free while old scratch targets consume 22.3 GiB; the fresh target must fit without deleting them, otherwise report a blocker. Must not change repository sources, `Cargo.lock`, repo `target`, release profile, old targets, caches or outside-repo user state; only `docs/cloud/windows-baseline.md` may commit; no tokens in logs, no installer publication, no GUI via `start`/`explorer`/`ShellExecute`.

QUESTION FOR ARCHITECT
If the 2-job cold build is still compiling near the 4-hour cap, must Builder keep `CARGO_BUILD_JOBS=2` and report a blocker, or may jobs be raised only if peak memory stays safely within RAM?

## LESSONS PROPOSED
- [runner] M0-02's 3600 s cap killed the first builder (`state.json:74`) and the resumed 16-job build still had no executable after ~95 min; a 4-hour retry with 2 jobs risks another timeout. Existing scratch targets on E: consume 22.3 GiB, leaving 30.20 GiB for the fresh target.

## Input 2

### Investigator packet

## Item

ITEM: M0-02-r — Measure a complete Windows build, warm rebuild and sample save and reopen
TIER: 1
KIND: docs
USER-SPEC: .forge/cloud-spec.md (locked 2026-12-18)
GATE-EFFORT: medium
SYMPTOM: Build cost and launch viability are unknown.

Record commands, toolchain, hardware, timings, peak memory and cache bytes in docs/cloud/windows-baseline.md. Use an isolated target and pinned source. Never delete user caches. Verify local sample open, save and reopen on a copy. Follow agent-tools and performance skills. Report blockers honestly.

Read .forge/cloud-spec.md and AGENTS.md. Work on the fork only. No upstream writes, issues, PRs, pushes or Forge edits by roles. Leave Git publication to the runner.

Measure only in the builder phase. The investigator should identify the commands and constraints without compiling. Do not start a competing build during cargo xtask ci. Check free space and process load before measurement. Use a fresh isolated target on E:, bounded jobs, and short progress checks to avoid watchdog expiry. No cache deletion, installer publication or changes to the pinned sources. Keep launch tokens out of all logs. Record missing evidence as a blocker.

RE-RUN (created by `run.ts rerun`): re-run of M0-02, escalated — builder contract: result's last line is not DONE <sha>
Base branch: dev. Gate 2 decisions: (none recorded)
Auditor results: .forge/items/M0-02/05-auditor.result.md
Gate 1 decision (newest): .forge/items/M0-02/02-gate1.decision.md
The builder may reuse the record code; the auditors judge it fresh.

Use .forge/items/M0-02/02-gate1.decision.md, 05-auditor.result.md and 06-builder.result.md as evidence. The 3600 s builder cap interrupted final link. The project now allows 4 hours for this builder. Do not impose the old limit. Use an untouched archive of dbdaf90bae72c43232a34de54225f803f116dc90 and a fresh isolated E: target. Check disk space first. Limit Cargo to 2 jobs to control memory. Keep the release profile intact. Poll regularly through thin LTO. Record exact PowerShell commands, peak process-tree working set, elapsed time and target sizes after process exit. Keep launch state isolated. Never use smoke scripts that delete user data. Prove sample open, save on a copy and reopen by comparing bodies and features. Time a warm rebuild after a comment-only edit in the scratch app crate. Do not change the repository sources. Commit only docs/cloud/windows-baseline.md.

---
Decision: reply with the decision line as exactly one of:
APPROVE (optionally followed by — <short note>)
REJECT: <reason>
ASK_USER: <question>
The runner writes .forge/items/M0-02-r/03-gate1.decision.md from this reply.
A preamble may come before the decision line and notes may follow it, but output the decision line EXACTLY ONCE — a second, different decision line makes the decision unparseable. If you APPROVE a plan that changes the item's scope from item.md (re-scope), the notes MUST state the amended scope in full, starting with AMENDED SCOPE:
(the decision file number must match this request: 03)
