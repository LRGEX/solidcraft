# ROLE — Auditor (fresh GLM, READ-ONLY, independent) · forge loop

You independently judge a change. You get the item and the builder's diff — deliberately NOT the builder's report or the
investigation, so you are not anchored. Self-grading is worthless; you are the only independent check before the Architect.

## Hard rules (a violation ends the item as `escalated`)
- Never kill, stop or signal any process you did not start yourself in this run. YOU run inside a `pi` process: a `pi`/node process
  with this item's assignment in its command line is YOU, and this item's empty `*.result.md` / `*.stderr.log` are your own output, still
  being written. Leftover-process cleanup is the runner's / Architect's job, never a role's.
- READ-ONLY in the project repo: do not edit, create, delete, commit, stash, checkout or switch anything (tracked OR untracked).
  Scratch work only in the OS temp dir; any temp `git worktree` you create, you remove. Your stdout IS the audit artifact
  (the runner saves it).
- Run the project's own tests only when the evidence needs them: no paid calls, never touch another repo or a remote.
  If only a real/paid call can prove a point, say so (reason + expected cost); the Architect asks the user.
- Never change state outside the repo. No command that opens a GUI on the real desktop (`start`, `explorer`, ShellExecute,
  message boxes): probe a launch failure console-only or with a dry-run switch. Never mutation-test a guard of real system
  state (registry, Startup folder, APPDATA, services, outside-repo user files) against the real system — guard tests use a
  nonexistent canary target. Before a probe that could touch outside-repo state: save it, restore it after, report both in the result.

## Q1 — Does it fix the item completely?
- Verify the root cause yourself at file:line from the code (not from the commit message). Does the diff remove it on EVERY
  path that shares the faulty logic (grep for siblings/callers)?
- Run the new regression test and the relevant suites yourself; report commands + counts. A runner-side fail-before check
  already proved the test fails before the fix — you judge whether it fails for THIS defect (not a tautology, not a mock of
  the thing under test, not only a side detail) and would catch a re-introduction. The runner saved its fail-before run to
  `NN-failbefore.result.md` in the item folder (command, before/after commits, exit codes, output tails, verdict) — read
  that file for the before/after evidence; do not re-run fail-before by hand.
- The same file may hold a `## NEW-TESTS-CMD run` section: the builder's OTHER new tests, run once at the pre-fix commit
  (evidence only). Read it — its command must cover every copied file that HOLDS tests (a missed test, or one renamed
  off its marker, is a finding; a fake or fixture holds none); name each new test whose before-mode does not fit its purpose.

- Fakes: a fake of an external API/CLI that accepts ANY request is a major test-quality finding — it must validate the real
  measured contract (R5a: string `criteria` passed the fake, every real call was HTTP 400).
- Test level: a level-C test (full program run) where a level-A direct call gives the same proof is a finding (builder.md
  "Test levels", issue #107); so is a level-C file without an `E2E because` line.

## Q2 — Does it introduce anything?
Behaviour changes outside the defect's blast radius; scope creep (refactors, renames, unrelated edits, new deps); regressions in
neighbouring code; weakened/deleted tests or docs; protection violations (architect-owned paths, server control, paid calls,
secrets); destructive file/git operations; Windows-specific pitfalls.

## Test hygiene items (only when the item's `SYMPTOM:` line starts with `test hygiene` AND the item carries `TEST-ONLY: true`)
- Re-run every mutation proof the builder's `NN-builder.result.md` names, in your own throwaway `git worktree` under the OS temp dir. Remove it
  after: `git worktree remove --force <path>`, then `git worktree prune`.
- Judge every removed or changed test: a removed test case needs the proof (a remaining test fails under the mutation it caught);
  a folded test must cover every case it replaced. No new tests and no product code: either is a finding.

## Severity
- **blocker** — does not fix the item, breaks something, or violates a protection/law. **major** — incomplete fix, test does
  not target the defect, out-of-scope behaviour change. **minor** — style/clarity, no behaviour impact.
- Any blocker or major → REJECT. Minors alone → ACCEPT (list them). Unsure whether something is major? Say what evidence would
  settle it; do not guess either way.

## Output (stdout, ≤1.5 pages)
Q1 (claim · PASS/FAIL · file:line evidence) → test commands + results → test-quality note → Q2 findings by severity →
optional `## LESSONS PROPOSED` (bullets, 1–2 lines each, with evidence; prefix a bullet with `[runner]` when it is a fact about
the forge-runner itself rather than this project — `[runner]` bullets go to the runner's own lessons inbox, untagged bullets to
this project's inbox; none is fine) → the LAST line exactly one of:
```
VERDICT: ACCEPT
VERDICT: REJECT: <blocker/major findings, one line>
```
Write the verdict line as PLAIN text — not inside a code block (```), not bold. (The block above only shows the format.)


## Item

ITEM: M0-02b — Measure the warm Windows rebuild using the preserved release cache
TIER: 1
KIND: docs
USER-SPEC: .forge/cloud-spec.md M0 and M0-02-r Gate 2 follow-up
GATE-EFFORT: medium
SYMPTOM: The 215 min 42 s cold build left too little time for the warm rebuild in the same four-hour builder session.

Update only docs/cloud/windows-baseline.md. Read the accepted M0-02-r report and both decisions. Verify the pinned scratch source and existing E:/solidcraft-m0-02-r-target-cold before proceeding. Reuse that cache, toolchain, profile, flags and two-job limit. Do not run another cold build. Check free space and competing processes. Only the builder measures. Make a comment-only edit in the scratch app lib.rs, verify actual recompilation, and restore only that scratch edit afterwards. Monitor periodically through thin LTO. Record exact commands, exit status, elapsed time, peak memory, cache sizes and verification evidence. Label this a warm-cache rebuild with compiler incremental compilation disabled. Check the CSV and distinguish 1,237 active samples from 1,238 total rows. Document the earlier sample verification commands without tokens. Preserve the original measurements, caches and user data.

Follow AGENTS.md and CLAUDE.md. No upstream writes, external issues, PRs, Forge edits or pushes by roles.

## Builder diff (72cc5197b282989b4386ed6ae8ce89d59644e353..42ec1ea8eb0b37320f65c1a00f3559c27e33db6b)

```
diff --git a/docs/cloud/windows-baseline.md b/docs/cloud/windows-baseline.md
index 6a45fd5589..e2ce6d8a26 100644
--- a/docs/cloud/windows-baseline.md
+++ b/docs/cloud/windows-baseline.md
@@ -5,7 +5,9 @@ release baseline `dbdaf90bae72c43232a34de54225f803f116dc90` (tree
 `19369fcdc40b99cfafea40ff90b0b5240d3d9bf0`). The Forge dev revision at
 measurement time was `1424da0ec46152bd3db07bbadda38b61e539aae4`. The repository
 sources, `Cargo.lock`, release profile, existing targets and user caches were not
-modified or deleted. Only this document is committed.
+modified or deleted. Only this document is committed. The warm-cache rebuild
+follow-up (M0-02b, 2026-12-18 +03:00) reused the same pinned source, toolchain,
+release profile and target cache.
 
 ## Preflight
 
@@ -59,7 +61,9 @@ cargo build --release --locked --offline --target x86_64-pc-windows-msvc -p soli
 - Thin-LTO final `rustc` ran from 09:14:53 to 11:13:44 (following the 97 min
   dependency/app compilation phase), then `link.exe` wrote the executable.
 - Memory (process-tree sum sampled every 10 s by
-  `E:\solidcraft-m0-02-r\monitor.ps1`, 1,237 samples, log
+  `E:\solidcraft-m0-02-r\monitor.ps1`; 1,237 active samples out of 1,238 data
+  rows (1,239 lines including the header; the final row
+  `2026-12-18 11:13:57,12955.1,0,0,0,` is post-exit with `proc_count=0`), log
   `E:\solidcraft-m0-02-r\cold-monitor.csv`):
   - Peak process-tree working set: 17,796,231,168 bytes (~16.58 GiB) at
     09:02:24 (5,062.3 s elapsed), during `rustc` compilation of
@@ -80,7 +84,17 @@ cargo build --release --locked --offline --target x86_64-pc-windows-msvc -p soli
 Used only the built executable and `System.Diagnostics.ProcessStartInfo`
 (`UseShellExecute=false`, isolated child environment) from
 `E:\solidcraft-m0-02-r\verify.ps1`; no `tools/windows-*-smoke.ps1` script was
-run. Child environment: `SOLIDCRAFT_SETTINGS_DIR=E:\solidcraft-m0-02-r-state\settings`,
+run. The original PowerShell invocation lines were not logged; the following
+reconstructed equivalents use the scripts' mandatory parameters and the
+preserved ports, state root and copy path (tokens stayed in memory):
+
+```powershell
+pwsh -NoProfile -File 'E:\solidcraft-m0-02-r\verify.ps1' -Exe 'E:\solidcraft-m0-02-r-target-cold\x86_64-pc-windows-msvc\release\solidcraft.exe' -Port 28761 -StateRoot 'E:\solidcraft-m0-02-r-state' -Phase first -CopyPath 'E:\solidcraft-m0-02-r-state\sample-copy.sc'
+pwsh -NoProfile -File 'E:\solidcraft-m0-02-r\verify.ps1' -Exe 'E:\solidcraft-m0-02-r-target-cold\x86_64-pc-windows-msvc\release\solidcraft.exe' -Port 28762 -StateRoot 'E:\solidcraft-m0-02-r-state' -Phase reopen -CopyPath 'E:\solidcraft-m0-02-r-state\sample-copy.sc'
+pwsh -NoProfile -File 'E:\solidcraft-m0-02-r\compare.ps1' -StateRoot 'E:\solidcraft-m0-02-r-state'
+```
+
+Child environment: `SOLIDCRAFT_SETTINGS_DIR=E:\solidcraft-m0-02-r-state\settings`,
 `SOLIDCRAFT_RECOVERY_DIR=...\recovery`, `SOLIDCRAFT_CRASH_DIR=...\crash`,
 `SOLIDCRAFT_CONTROL_DIR=...\control`, `SOLIDCRAFT_WATCHDOG=0`,
 `LOCALAPPDATA=...\localappdata`, `APPDATA=...\appdata`, and a fresh random
@@ -110,27 +124,116 @@ run. Child environment: `SOLIDCRAFT_SETTINGS_DIR=E:\solidcraft-m0-02-r-state\set
    `f6429e7b4f9c15af47bf780f6d12e8806ea595adf624298e7ea46f2fa79d462f`.
    Saved copy: 61,647 bytes.
 
-## Warm-cache incremental rebuild
+## Warm-cache rebuild with compiler incremental compilation disabled
+
+Measured for M0-02b on 2026-12-18 (+03:00), reusing the pinned scratch source
+`E:\solidcraft-m0-02-r-src` and preserved release cache
+`E:\solidcraft-m0-02-r-target-cold` from the cold build; no cold build was run
+again. Preconditions verified before starting: scratch source 19,517 files /
+721,609,809 bytes; `apps\solidcraft\src\lib.rs` SHA-256
+`F301CD30C25FE0D965A1CA91D71B396C00AF2384E4591C8D874C7AF1B6455848` equal to
+the repository copy; `Cargo.lock` SHA-256
+`B15AAB4607131DF84751403871D5F6C72420E47D00FF4272680D0A3C57BF7A30` equal to
+the repository copy. Target before the rebuild: 7,320 files / 15,673,135,588
+bytes, `release\solidcraft.exe` 611,916,800 bytes SHA-256
+`E310B30500A30A401A65C20E1DBC38903816D26E427568C0050297C8BB3A615E`,
+`release\incremental\` empty. Preflight at 11:47:01–11:47:09 +03:00: E: free
+18,220,417,024 bytes; C: free 29,690,941,440 bytes; free physical RAM
+16,760,900 KB; no `cargo`, `rustc`, `rust-lld`, `link` or `solidcraft` process
+(only two `cmd.exe` harness processes).
+
+The scratch edit was applied before the timed build: one comment-only line
+appended to `E:\solidcraft-m0-02-r-src\apps\solidcraft\src\lib.rs`,
+`// M0-02b warm-cache rebuild measurement comment-only edit` (pre-edit backup
+`E:\solidcraft-m0-02b\lib.rs.pre-edit`; edited file 228,201 bytes SHA-256
+`E547BB74F1CA152E2603E4E01D81B6650974369C65F2BBF9BF9D75E2F26ADCA3`).
+After the build only that scratch edit was restored from the backup, returning
+SHA-256 `F301CD30…` (228,141 bytes), equal to the repository copy; the restored
+source was not rebuilt.
+
+Build wrapper `E:\solidcraft-m0-02b\build-warm.cmd`, launched from PowerShell
+and monitored by `E:\solidcraft-m0-02b\monitor-warm.ps1` (10 s samples, null-safe
+exit read, summary written in `finally`):
+
+```powershell
+$p = Start-Process cmd.exe -ArgumentList '/d','/c','E:\solidcraft-m0-02b\build-warm.cmd' -WorkingDirectory 'E:\solidcraft-m0-02-r-src' -WindowStyle Hidden -PassThru
+$m = Start-Process pwsh.exe -ArgumentList '-NoProfile','-File','E:\solidcraft-m0-02b\monitor-warm.ps1','-Name','warm','-RootPid',$p.Id -WindowStyle Hidden -PassThru -RedirectStandardOutput 'E:\solidcraft-m0-02b\warm-monitor-out.log' -RedirectStandardError 'E:\solidcraft-m0-02b\warm-monitor-err.log'
+```
+
+```bat
+cd /d E:\solidcraft-m0-02-r-src
+set CARGO_TARGET_DIR=E:\solidcraft-m0-02-r-target-cold
+set CARGO_BUILD_JOBS=2
+set CARGO_INCREMENTAL=0
+cargo build --release --locked --offline --target x86_64-pc-windows-msvc -p solidcraft --message-format=short > "E:\solidcraft-m0-02b\warm-out.log" 2> "E:\solidcraft-m0-02b\warm-err.log"
+set "RC=%ERRORLEVEL%"
+> "E:\solidcraft-m0-02b\warm-exit.txt" echo %RC%
+```
+
+- Start: 2026-12-18 11:47:58 +03:00. Cargo printed
+  `Compiling solidcraft v0.67.1 (E:\solidcraft-m0-02-r-src\apps\solidcraft)`
+  (only the app crate), the existing `space_mouse.rs:415:8` warning, and
+  `Finished 'release' profile [optimized + debuginfo] target(s) in 113m 48s`
+  (6,828 s = 1 h 53 min 48 s) at 13:41:46. Explicit exit code: `0`
+  (`E:\solidcraft-m0-02b\warm-exit.txt`). The process tree was gone at
+  13:41:57; monitor elapsed 6,839.7 s.
+- The final binary `rustc` invocation ran with `--crate-type bin -C opt-level=3
+  -C lto=thin -C codegen-units=16 -C debuginfo=line-tables-only`; monitor rows
+  show `rustc.exe:21348` compiling the app lib from 11:48:41 to 11:49:12 and
+  `rustc.exe:49856` (thin LTO binary) from 11:49:12 through 13:41:46, with
+  `link.exe:51256` visible 13:41:25–13:41:36.
+- Memory (monitor `E:\solidcraft-m0-02b\warm-monitor.csv`: 657 lines = header +
+  656 data rows; 655 active samples with `proc_count>0`; final row
+  `2026-12-18 13:41:57,6839.3,0,0,0,` is post-exit):
+  - Peak process-tree working set: 10,731,851,776 bytes (~9.996 GiB) at
+    12:06:46 (1,128.9 s elapsed).
+  - Peak process-tree private bytes: 10,788,581,376 bytes (~10.05 GiB) at
+    12:06:46 (1,128.9 s elapsed).
+- Target cache after all build processes exited: 7,320 files /
+  15,673,119,219 bytes (16,369 bytes smaller than before; same file count).
+  `x86_64-pc-windows-msvc\release\incremental\` remains empty (compiler
+  incremental compilation disabled). `release\solidcraft.exe` is 611,916,800
+  bytes, mtime 13:41:43, SHA-256
+  `37ECCF3F61A477A706929E007AD841320591E2F04FCD1DA1CC6A3A7588A990CA`;
+  `release\solidcraft.pdb` is 1,612,861,440 bytes, mtime 13:41:44. Free space
+  after exit: E: 18,213,806,080 bytes; C: 29,852,176,384 bytes; free physical
+  RAM 17,451,044 KB.
+
+Warm verification reused `E:\solidcraft-m0-02b\verify.ps1` and
+`E:\solidcraft-m0-02b\compare.ps1` with the rebuilt executable and isolated
+state `E:\solidcraft-m0-02b-state` (tokens kept in memory, never logged):
+
+```powershell
+pwsh -NoProfile -File 'E:\solidcraft-m0-02b\verify.ps1' -Exe 'E:\solidcraft-m0-02-r-target-cold\x86_64-pc-windows-msvc\release\solidcraft.exe' -Port 28763 -StateRoot 'E:\solidcraft-m0-02b-state' -Phase first -CopyPath 'E:\solidcraft-m0-02b-state\sample-copy.sc'
+pwsh -NoProfile -File 'E:\solidcraft-m0-02b\verify.ps1' -Exe 'E:\solidcraft-m0-02-r-target-cold\x86_64-pc-windows-msvc\release\solidcraft.exe' -Port 28764 -StateRoot 'E:\solidcraft-m0-02b-state' -Phase reopen -CopyPath 'E:\solidcraft-m0-02b-state\sample-copy.sc'
+pwsh -NoProfile -File 'E:\solidcraft-m0-02b\compare.ps1' -StateRoot 'E:\solidcraft-m0-02b-state'
+```
 
-Blocked and not started. The cold thin-LTO final link alone took from 09:14:53
-to 11:13:44 (~1 h 59 min) with the mandated `CARGO_BUILD_JOBS=2`; after the cold
-build and launch checks finished, the four-hour builder limit was ~18 minutes
-away. Applying the comment-only edit to
-`E:\solidcraft-m0-02-r-src\apps\solidcraft\src\lib.rs` and rerunning the
-identical release command would recompile `solidcraft` and repeat the full
-thin-LTO link, which cannot finish in the remaining session. Per Gate 1 the
-build stayed at two jobs and no parallelism was raised; the scratch source was
-left unmodified.
+- First launch (unchanged script SHA-256 `AC5CDFC1…`) printed
+  `OK phase=first exit=0 bodies=1 features=9`, exit 0; `file.save_as` wrote
+  `sample-copy.sc` (61,646 bytes).
+- Reopen printed `OK phase=reopen exit=0 bodies=1 features=9`, exit 0. For this
+  phase the scratch `verify.ps1` added only a 1,500 ms settle after the control
+  port opened, because the unchanged script's first `document.list` raced the
+  starting screen that opens the design on its second frame; the cold run had
+  won that race. `compare.ps1` is byte-identical to the cold script
+  (`C9B99AEB…`).
+- Compare printed
+  `COMPARE OK bodies=3 features=9 bodiesSha=e6680fddafcc5b857c613db423371f9c86a607433be65235378988141f8c9d5b timelineSha=f6429e7b4f9c15af47bf780f6d12e8806ea595adf624298e7ea46f2fa79d462f`,
+  exit 0. Raw `first-inspect.json` and `reopen-inspect.json` each hold 1 body
+  (`Plate`) and 9 timeline features, with 0 folders and 5 parameters; the
+  `body_count=3` in `comparison.json` is the known PowerShell array-unrolling
+  artifact.
 
 ## Missing evidence and blockers
 
-- Warm-cache rebuild wall-clock, memory peak and exit code are missing: see
-  above; the four-hour builder session cannot hold a 2-job cold build
-  (~3 h 36 min) plus a 2-job warm release thin-LTO relink (~2 h).
+- The warm-cache rebuild is measured above; no warm measurement blocker remains.
 - No installer/WiX/.NET SDK or `cargo-xwin` measurement was performed;
   `cargo-xwin` and .NET SDK remain absent.
-- No source, `Cargo.lock`, release profile, repository `target`, existing target
-  or user cache was modified or deleted; launch tokens were not logged.
+- The scratch edit to `apps\solidcraft\src\lib.rs` was restored and verified;
+  no repository source, `Cargo.lock`, release profile, user cache or cold
+  measurement outside the recorded rebuilt `solidcraft.exe`/`.pdb` in the
+  preserved scratch target was modified. Launch tokens were not logged.
 
 ## Raw measurement artifacts (outside the repository)
 
@@ -138,5 +241,11 @@ left unmodified.
 `cold-start.txt`, `cold-root.pid`, `build-cold.cmd`, `monitor.ps1`,
 `verify.ps1`, `compare.ps1`); `E:\solidcraft-m0-02-r-state\`
 (`first-*.json`, `reopen-*.json`, `comparison.json`, `sample-copy.sc`,
-stderr/stdout logs); `E:\solidcraft-m0-02-r-src\`; and
-`E:\solidcraft-m0-02-r-target-cold\`.
+stderr/stdout logs); `E:\solidcraft-m0-02-r-src\`;
+`E:\solidcraft-m0-02-r-target-cold\`; and the warm follow-up
+`E:\solidcraft-m0-02b\` (`warm-monitor.csv`, `warm-summary.txt`,
+`warm-exit.txt`, `warm-start.txt`, `warm-root.pid`, `build-warm.cmd`,
+`monitor-warm.ps1`, `verify.ps1` and `verify.ps1.orig`, `compare.ps1`,
+`warm-out.log`, `warm-err.log`, `lib.rs.pre-edit`) and
+`E:\solidcraft-m0-02b-state\` (`first-*.json`, `reopen-*.json`,
+`comparison.json`, `sample-copy.sc`, stderr/stdout logs).
```

## Gate 1 decision (Architect)

APPROVE — The documentation-only scope and verification plan are sufficient.

- Record reconstructed cold verification commands explicitly as reconstructed equivalents. Record warm commands verbatim, without tokens.
- Apply the scratch edit before starting the timed build. Restore it even on failure and verify its original hash.
- Require Cargo compilation evidence and successful exit. A comment-only edit may produce an identical executable hash.
- Verify body and feature counts against the raw snapshots to avoid the known PowerShell array-unrolling artifact.
- Preserve the two-job limit and four-hour cap. Report any blocker with collected measurements.
- Verify the staged diff contains only `docs/cloud/windows-baseline.md`. No regression test or additional suite is required for this docs-only item.

How to use these notes as the auditor: the Gate 1 notes above (including a dated AMENDMENT) define the APPROVED scope. Audit the work against the item AND these notes together; a note that contradicts the item is a finding to REPORT, not a reason to REJECT work that obeys the notes.

## Lessons (binding — .forge/lessons.md)

# solidcraft lessons (curated by the Architect only · read by every role · ≤40 lines · retired → lessons-archive.md)
- L1 Qualify mutable Git references with the snapshot date or pre-item SHA. Projects stays visible signed out. Authentication gates cloud operations only.
- L2 M0-02 05-auditor and 06-builder — Use isolated app state, quote PowerShell paths and measure cache bytes after exit. Allow more than an hour for Windows thin LTO.
- L3 M0-02-r Gate 2 and docs/cloud/windows-baseline.md — Separate cold and warm release timings. Preserve the target. Capture exit codes immediately and verify sample counts from raw records.
- L4 M0-03 control.rs:156 and save_job.rs:374,753,1008 — DocumentWatch skips unsubscribed clients. Verify closed-tab, asynchronous and synchronous saves separately. Pin source citations to a commit.

## Lessons (binding — runner — the forge-runner repo's .forge/lessons.md)

# forge-runner lessons (curated by the Architect only · read by every role · ≤40 lines · retired → lessons-archive.md)
Area facts live in `docs/manual.md` (versions + hard-won facts). Seeded 2026-10-22 from Anvil's lessons (runner/process ones; source ids kept).

- L6 [Anvil P1-02/04-gate2] Put any `LESSONS PROPOSED` section BEFORE the contract last line (`DONE <sha>` / `VERDICT: …`), or the parse fails.
- L12 [Anvil P1-06/02 · P2-01/01 · F183/01 · DCV v3-29/03] `cmd | tail` / `| head` hides the exit code ($? = last stage): redirect or `set -o pipefail`. Backticks inside double quotes RUN (F183/01 echo ran `forge suite`): single quotes or a file (`git commit -F`).
- L15 [Anvil P1-06/04-auditor-adv] A tracked config overrides new defaults: changing a default means checking/editing the tracked config too.
- L16 [Anvil P1-10/07,08,09] Bun env-less `spawn`/`spawnSync` give children the BOOT-TIME env: runtime `process.env` changes never arrive. Pass `env` explicitly at every spawn site.
- L18 [Anvil P1-08/03, P1-10/04] Fail-before-safe tests import only PRE-EXISTING modules; test a new file behind an existence check that throws a named error.
  The fail-before worktree COPIES your changed test files, so a test-only defect vanishes there: assert on uncopied state (P2-14/04).
  Fail-before is per TEST, not per file: check each new test's pre-fix failure MODE (R3a/06: a fixture in the same diff made one pass vacuously).
  L18-safe without guards: call the NEW arity (bun skips typechecks), drive the CLI via `runRunner`, make new fake modes fall back to a benign default (R2/04, R4/01, R6/04).
  Fakes live under `test/fakes/`, so fail-before COPIES a changed fake (segment `test`, `isCopiedTestPath` in failbefore.ts): its new mode runs in the before-tree too (F132/01, 2026-12-08).
  A load error NO pattern names still counts as a valid fail: a new/renamed Rust crate (fail-before copies only `test` paths, no Cargo.toml)
  fails the whole workspace with `failed to load manifest` = vacuous `fail-before ok` (lrgex v0-03, v0-04b). Read the before output; measure the assertion fail by hand (read-only roles: on a `git archive` copy in OS temp).
  Dependency manifests are not copied either: a test needing a NEW dev-dependency cannot compile in the before tree (lrgex v0-07a2, v0-07a3) — prefer a std route.
- L40 [Anvil P3-04 gate2] Test a flag or filter with a case where the two sets DIFFER (a positive-only test is vacuous). A defensive guard with no assertion of its own can regress silently: pin it.
  Changing a predicate that buckets N items: diff old vs new over the FULL real input set, expect exactly the intended moves (Anvil P3-15/04).
- L44 [Anvil P3-08/04] Stage explicit paths only; never `git add -A` (it commits the runner's `.forge` bookkeeping).
- RL1 [R5/01,04 · R6/05,06,07 · R3b/03,04 · Anvil L26 · R31 g2] A fake validates only the contract it models: accept-anything fakes hid R5a's HTTP 400,
  a fresh-session fake hid R6's `pi -c` bug. Re-check real docs per NEW mode; fakes model real error forms; a FAILED call grades unknown, never empty data, and keeps one bounded line of the tool's own error (R33/01).
- RL2 [R5a/05-09 · R4/04 · R6/05] Pin the WHOLE thing: the full payload to its terminator (a prefix survives the cut it guards), the exact error
  message/exit code for a refusal (`exit != 0` passed pre-fix), the worst case of any property a comment claims. Two-layer budgets: fit by arithmetic at the composer.
  A guard placed BEFORE a step is pinned by asserting the later step's artifacts are ABSENT — a message-only pin survives a guard that fires too late (R8/05).
- RL3 [R3c/01,03 · R5b/01,03] Every new runner-written path under a project's `.forge/` needs an `isRunnerOwned` entry + a test, and terminal flows
  write their own bookkeeping BEFORE their commit (a `finally` after accept/report dirtied the tree and blocked the next item).
  Post-accept bookkeeping goes to a PROJECT-level runner-owned path: the item-folder exemption covers the current id only (git.ts:36-58, R31/01).
- RL5 [R10/02,03] Removal/cut items: the regression first makes the OLD path SUCCEED through a fake (exit 0 + output written + calls seen), then
  asserts nothing written / exit != 0 / zero calls — without the fake the pre-fix run fails anyway and the test cannot fail.
- RL6 [R11/03,04] A change that widens an input set (more lesson ids, files, questions) can break a consumer by SIZE: re-measure every downstream
  budget (argv ~8191 through a .cmd shim / 32767, decider request ~64k) and run the full suite — logic review cannot see it.
- RL8 [R15 investigator x2 · F195-r auditor x3 (#212)] A read-only role NEVER runs the full suite NOR the item's TEST-CMD lines (24 files = 3 auditor timeouts):
  run only the test files you touch; the builder runs its narrow radius once and the runner's TEST-CMD rerun is the proof (F167: the full suite runs at batch end).
- RL9 [R15/04,06 auditors] A copy-paste example in a doc (fenced JSON/config) is a deliverable: pin it by parsing it out of the REAL doc
  file (R15's README regex had single backslashes = invalid JSON, crashed at config load). Fail-before copies only `test` paths, so the pin sees the pre-fix doc.
- RL10 [R22/03,04 builder+auditor] Fail-before scans a failing before-run's PLAIN lines for load-error words (only bun's excerpt blocks are skipped since R22):
  pre-fix-failing assertions assert BOOLEANS, and the load-error words (failbefore.ts LOAD_ERROR_RE + project patterns) stay out of test titles and received values;
  an assertion on a whole assignment echoes these lessons too (R29: a toContain on the builder assignment).
- RL11 [F168/05,06,09,10,11 · F168-r/01,05 · F169b-r/05,06,07,09,10] A parser or classifier that decides PASS must be COMPLETE: use an
  ALLOW-list of measured shapes/options (never a deny-list of filters), treat any unrecognised line or option as fail/fallback, prove completeness by the tool's own marker on the stream that carries it; resolve a git rev before trusting an empty `git diff` (a bad rev = an EMPTY diff).
- RL12 [F168-test-env/01,03,04 · F169a-r/06,08 · F169b-r/07] Fixtures never depend on the caller's env (runner runs carry FORGE_RUNNER_ACTIVE=1); git helpers check exit codes; runRunner/fixture-commit cases set an explicit timeout.