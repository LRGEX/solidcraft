# Gate 2 request — item M0-02-r (2026-12-18T08:22:54.450Z)

Ledger: .forge/ledger.md — read it together with this request.
Gate rules live in CLAUDE.md at the repo root.

## Input 1

### Audit verdict

## Q1 — Does it fix the item completely? **PASS** (with the Gate 1-approved blocker recorded)

**Claim:** `docs/cloud/windows-baseline.md` records the M0-02-r cold build, launch/save/reopen verification with exact body/feature comparison, and honestly records the warm-cache rebuild as blocked by the 4-hour builder cap.

**Independent evidence (verified against artifacts, not the report):**
- **Scope:** `git diff --name-status 1424da0ec4..4e408acb10` = `A docs/cloud/windows-baseline.md` (142 lines); commit touches that file only; `git status --short` shows only runner-owned `.forge/` untracked. Repo `target/` untouched (mtime 04:18, nothing newer than 07:20).
- **Pinned source:** `dbdaf90^{tree}` = `19369fcdc4…` matches doc:3-5. Archive `E:\solidcraft-m0-02-r-src.zip` is 298,301,680 B; extracted `-src` = 19,517 files / 721,609,809 B (matches doc:23-33 and `git ls-tree` count). `Cargo.lock` raw SHA-256 = `b15aab46…` matches doc and repo working copy; `apps/solidcraft/src/lib.rs` raw SHA-256 = repo working copy = pinned blob modulo LF (`f301cd30…`), so the comment-only edit was indeed not applied.
- **Cold build (`doc:35-76`):** `build-cold.cmd` matches (2 jobs, isolated E: target, `CARGO_INCREMENTAL=0`, release/locked/offline/msvc). `cold-err.log` ends `Finished 'release' profile [optimized + debuginfo] target(s) in 215m 42s`; 07:38:02 + 215m42s = 11:13:44 = doc:49-52. `solidcraft.exe` exists, 611,916,800 B. `cold-exit.txt` is 0 bytes, matching the honest doc:54-58 note.
- **Memory/target (`doc:61-72`):** `cold-monitor.csv` recompute: peak WS 17,796,231,168 at 09:02:24; peak private 22,599,229,440 at 09:13:34; last elapsed 12,955.1 s — all exact matches. Target after exit = 15,673,135,588 B / 7,320 files — exact match.
- **Launch/save/reopen (`doc:78-112`):** `verify.ps1` launches the built exe with `--sample --control 28761` (first) and without `--sample` with the saved path (`--control 28762`), isolated `SOLIDCRAFT_*`/`LOCALAPPDATA`/`APPDATA` under `-state`, `UseShellExecute=false`, no smoke script. Saved artifacts are real: `Sample Plate`, 1 body (`Plate`), 9 features, `sample-copy.sc` 61,647 B; recomputed canonical SHA-256 of bodies `e6680fdd…` and timeline `f6429e7b…` match doc:107-110 exactly; bodies/timeline/folders/params equal between pre-save and reopen. No 64-hex control token in any log/state file.
- **Blocker is genuine and allowed:** builder session started 04:33:51Z (07:33:51 +03); cold build finished 11:13:44, launch checks ~11:16, leaving ~18 min before the 4h cap, while a 2-job thin-LTO app relink takes ~2h (cold final rustc 09:14:53–11:13:44). Gate 1 explicitly permits: keep 2 jobs, preserve measurements, report the blocker.

**Test commands/results:** docs-only; no tests, no `NN-failbefore.result.md`, Gate 1 waives regression test. Read-only commands run: `git diff/show/status/ls-tree/sha256sum`, awk recompute over `cold-monitor.csv`, file-count/byte sums over target/src, `pwsh` canonical-hash recomputation, review of scripts/logs/JSON. No paid calls, no GUI, no mutations.

**Test-quality note:** N/A (no tests/fakes added). The launch verification script drives the real built exe over the real control protocol and compares actual nonempty body/feature arrays; not a tautology.

## Q2 — Does it introduce anything?

- **Blocker/major:** none. No product code, deps, tests, docs weakened, pending-format files, or protection violations; user caches/repo target/pinned sources untouched; tokens not logged.
- **Minor:**
  1. `doc:62` says “1,237 samples”; `cold-monitor.csv` has 1,238 data rows (peaks/timings still exact).
  2. `doc:78-111` records the build wrapper/Start-Process command and all control calls, but not the exact PowerShell invocation lines for `verify.ps1`/`compare.ps1` (item asks for exact PowerShell commands); scripts are preserved only on E:.
  3. `comparison.json` reports `before_body_count`/`after_body_count` = 3 because `compare.ps1`'s `Normalize` unrolls a 1-element array, making `.Count` the body object's 3 keys; `feature_summary` also reads a nonexistent `kind` field (trailing colons). The doc correctly reports 1 body / 9 features, and the equality+hashes are genuine (recomputed).
  4. `monitor.ps1`'s final summary write failed (`null-valued expression`), so no `cold-summary.txt`; CSV is complete and doc relies on CSV. Raw measurement artifacts exist only outside the repo (as required by “commit only docs/cloud/windows-baseline.md”), limiting independent re-verification off-host.

## LESSONS PROPOSED
- A 2-job cold release thin-LTO build is 3h36 and the warm app relink ~2h: a 4-hour builder cap cannot hold cold + warm measurements on this host; allow split/resumable measurement phases. Evidence: `docs/cloud/windows-baseline.md:49-60,113-125`, `cold-monitor.csv` 07:38:03–11:13:57.
- In measurement helper scripts write summaries in `finally` and avoid relying on PowerShell single-item array unrolling (`.Count` becomes key count); re-derive reported counts from raw data. Evidence: `monitor.ps1` error in `cold-monitor-err.log`; `comparison.json` body_count 3 vs `first-inspect.json` 1.

VERDICT: ACCEPT

## Input 2

### Builder

last line: DONE 4e408acb10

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
The runner writes .forge/items/M0-02-r/06-gate2.decision.md from this reply.
A preamble may come before the decision line and notes may follow it, but output the decision line EXACTLY ONCE — a second, different decision line makes the decision unparseable. If you APPROVE a plan that changes the item's scope from item.md (re-scope), the notes MUST state the amended scope in full, starting with AMENDED SCOPE:
(the decision file number must match this request: 06)
