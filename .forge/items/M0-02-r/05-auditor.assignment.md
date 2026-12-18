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

## Builder diff (1424da0ec46152bd3db07bbadda38b61e539aae4..4e408acb101b4bf55bc1f446746b87dffef53d46)

```
diff --git a/docs/cloud/windows-baseline.md b/docs/cloud/windows-baseline.md
new file mode 100644
index 0000000000..6a45fd5589
--- /dev/null
+++ b/docs/cloud/windows-baseline.md
@@ -0,0 +1,142 @@
+# Windows build and launch baseline
+
+Measured for M0-02-r on 2026-12-18 (+03:00) from an untouched archive of the pinned
+release baseline `dbdaf90bae72c43232a34de54225f803f116dc90` (tree
+`19369fcdc40b99cfafea40ff90b0b5240d3d9bf0`). The Forge dev revision at
+measurement time was `1424da0ec46152bd3db07bbadda38b61e539aae4`. The repository
+sources, `Cargo.lock`, release profile, existing targets and user caches were not
+modified or deleted. Only this document is committed.
+
+## Preflight
+
+- Time: 2026-12-18 07:35:04 +03:00.
+- Host: Windows 11 Pro 10.0.26300 build 26300; AMD Ryzen 9 3950X 16-Core / 32
+  logical processors; 34,262,790,144 bytes (31.9 GiB) RAM; NVIDIA GeForce RTX
+  5060 Ti (DX12, MSAA 4x reported by the launched app).
+- Toolchain: `rustc` 1.99.1 (58cf8f9c3 2026-10-13), `cargo` 1.99.1
+  (5f94df478 2026-08-27) at `C:\Users\n1a1b1\.cargo\bin\`, target
+  `x86_64-pc-windows-msvc`, PowerShell 7.6.11, Git 2.55.0.windows.3.
+- Competing builds: `Get-CimInstance Win32_Process` showed no `cargo`, `rustc`,
+  `rust-lld`, `xtask` or `solidcraft` process.
+- Free space: E: 32,424,431,616 bytes; C: 28,602,695,680 bytes. Free physical
+  RAM: 18,729,517,056 bytes.
+- Source archive (fresh, untouched): PowerShell command
+
+  ```powershell
+  git archive --format=zip --output='E:/solidcraft-m0-02-r-src.zip' dbdaf90bae72c43232a34de54225f803f116dc90
+  Expand-Archive -Path 'E:\solidcraft-m0-02-r-src.zip' -DestinationPath 'E:\solidcraft-m0-02-r-src' -Force
+  ```
+
+  The zip is 298,301,680 bytes; extraction gave 19,517 files (matching
+  `git ls-tree -r --name-only dbdaf90bae72c43232a34de54225f803f116dc90`) and
+  721,609,809 bytes. `Cargo.lock` SHA-256 matches the repository copy
+  (`B15AAB4607131DF84751403871D5F6C72420E47D00FF4272680D0A3C57BF7A30`).
+
+## Cold build
+
+Build wrapper `E:\solidcraft-m0-02-r\build-cold.cmd`, launched from PowerShell
+with `Start-Process cmd.exe -ArgumentList '/d','/c','E:\solidcraft-m0-02-r\build-cold.cmd' -WorkingDirectory 'E:\solidcraft-m0-02-r-src' -WindowStyle Hidden`
+and stdout/stderr/status redirected to `E:\solidcraft-m0-02-r\cold-*.log`:
+
+```bat
+cd /d E:\solidcraft-m0-02-r-src
+set CARGO_TARGET_DIR=E:\solidcraft-m0-02-r-target-cold
+set CARGO_BUILD_JOBS=2
+set CARGO_INCREMENTAL=0
+cargo build --release --locked --offline --target x86_64-pc-windows-msvc -p solidcraft --message-format=short
+```
+
+- Start: 2026-12-18 07:38:02 +03:00.
+- End: 2026-12-18 11:13:44 +03:00; cargo printed
+  `Finished 'release' profile [optimized + debuginfo] target(s) in 215m 42s`
+  (12,942 s = 3 h 35 min 42 s). The process tree was gone at 11:13:57;
+  monitor elapsed 12,955.1 s.
+- Exit code note: the wrapper's `echo %ERRORLEVEL%> cold-exit.txt` produced an
+  empty file (cmd parsed `0>` as a handle redirection); no explicit numeric exit
+  code was captured. Cargo's `Finished` line, the 611,916,800-byte
+  `x86_64-pc-windows-msvc\release\solidcraft.exe`, and successful launch/save/
+  reopen below establish success.
+- Thin-LTO final `rustc` ran from 09:14:53 to 11:13:44 (following the 97 min
+  dependency/app compilation phase), then `link.exe` wrote the executable.
+- Memory (process-tree sum sampled every 10 s by
+  `E:\solidcraft-m0-02-r\monitor.ps1`, 1,237 samples, log
+  `E:\solidcraft-m0-02-r\cold-monitor.csv`):
+  - Peak process-tree working set: 17,796,231,168 bytes (~16.58 GiB) at
+    09:02:24 (5,062.3 s elapsed), during `rustc` compilation of
+    `solidcraft-engine-app` and `eframe` with `CARGO_BUILD_JOBS=2`.
+  - Peak process-tree private bytes: 22,599,229,440 bytes (~21.05 GiB) at
+    09:13:34.
+- Target bytes after all build processes exited: 15,673,135,588 bytes in 7,320
+  files under `E:\solidcraft-m0-02-r-target-cold`; E: free 18,221,776,896
+  bytes, C: free 29,709,447,168 bytes. Raw build log:
+  `E:\solidcraft-m0-02-r\cold-err.log` (last lines only warnings:
+  "space_mouse.rs:415:8: warning: method record_all is never used").
+- Release profile was kept intact (`opt-level=3`, `lto="thin"`,
+  `codegen-units=16`, `debug="line-tables-only"`); compiler incremental
+  compilation was disabled (`CARGO_INCREMENTAL=0`, profile default false).
+
+## Launch, save and reopen verification
+
+Used only the built executable and `System.Diagnostics.ProcessStartInfo`
+(`UseShellExecute=false`, isolated child environment) from
+`E:\solidcraft-m0-02-r\verify.ps1`; no `tools/windows-*-smoke.ps1` script was
+run. Child environment: `SOLIDCRAFT_SETTINGS_DIR=E:\solidcraft-m0-02-r-state\settings`,
+`SOLIDCRAFT_RECOVERY_DIR=...\recovery`, `SOLIDCRAFT_CRASH_DIR=...\crash`,
+`SOLIDCRAFT_CONTROL_DIR=...\control`, `SOLIDCRAFT_WATCHDOG=0`,
+`LOCALAPPDATA=...\localappdata`, `APPDATA=...\appdata`, and a fresh random
+64-hex `SOLIDCRAFT_CONTROL_TOKEN` kept in memory (never written to logs).
+
+1. First launch: `solidcraft.exe --sample --control 28761`. Control calls:
+   `engine.execute {"command":"document.list","params":{}}` returned one active
+   design named `Sample Plate`, path null, dirty false;
+   `document.inspect {"timeline":"summary","bodies":true}` returned one body
+   (`Plate`, feature 2, visible true), 9 timeline summary features (ids 1–9),
+   and parameters. `engine.execute {"command":"file.save_as","params":{"path":"E:\\solidcraft-m0-02-r-state\\sample-copy.sc"}}`
+   returned ok, bytes 61647, name `sample-copy`; a second `document.list`
+   confirmed path `E:\solidcraft-m0-02-r-state\sample-copy.sc`, dirty false.
+   `app.quit {"ask":false}` returned `quitting: true`; process exited 0
+   (stdout/stderr in `E:\solidcraft-m0-02-r-state\first-*.log`).
+2. Reopen launch: `solidcraft.exe --control 28762 E:\solidcraft-m0-02-r-state\sample-copy.sc`
+   (no `--sample`). `document.list` returned active design `sample-copy` at the
+   saved path, dirty false; `document.inspect` captured the same shape;
+   `app.quit {"ask":false}` returned `quitting: true`, process exited 0.
+3. Comparison (`E:\solidcraft-m0-02-r\compare.ps1`, results in
+   `E:\solidcraft-m0-02-r-state\comparison.json`): bodies arrays equal (1 body,
+   `Plate`), timeline summary arrays equal (9 features: Base, Extrude1,
+   Fillet1, Holes, Holes, Boss, Boss, Bore, Bore), timeline_folders and
+   parameters equal. SHA-256 of canonical JSON: bodies
+   `e6680fddafcc5b857c613db423371f9c86a607433be65235378988141f8c9d5b`,
+   timeline
+   `f6429e7b4f9c15af47bf780f6d12e8806ea595adf624298e7ea46f2fa79d462f`.
+   Saved copy: 61,647 bytes.
+
+## Warm-cache incremental rebuild
+
+Blocked and not started. The cold thin-LTO final link alone took from 09:14:53
+to 11:13:44 (~1 h 59 min) with the mandated `CARGO_BUILD_JOBS=2`; after the cold
+build and launch checks finished, the four-hour builder limit was ~18 minutes
+away. Applying the comment-only edit to
+`E:\solidcraft-m0-02-r-src\apps\solidcraft\src\lib.rs` and rerunning the
+identical release command would recompile `solidcraft` and repeat the full
+thin-LTO link, which cannot finish in the remaining session. Per Gate 1 the
+build stayed at two jobs and no parallelism was raised; the scratch source was
+left unmodified.
+
+## Missing evidence and blockers
+
+- Warm-cache rebuild wall-clock, memory peak and exit code are missing: see
+  above; the four-hour builder session cannot hold a 2-job cold build
+  (~3 h 36 min) plus a 2-job warm release thin-LTO relink (~2 h).
+- No installer/WiX/.NET SDK or `cargo-xwin` measurement was performed;
+  `cargo-xwin` and .NET SDK remain absent.
+- No source, `Cargo.lock`, release profile, repository `target`, existing target
+  or user cache was modified or deleted; launch tokens were not logged.
+
+## Raw measurement artifacts (outside the repository)
+
+`E:\solidcraft-m0-02-r\` (`cold-monitor.csv`, `cold-err.log`, `cold-out.log`,
+`cold-start.txt`, `cold-root.pid`, `build-cold.cmd`, `monitor.ps1`,
+`verify.ps1`, `compare.ps1`); `E:\solidcraft-m0-02-r-state\`
+(`first-*.json`, `reopen-*.json`, `comparison.json`, `sample-copy.sc`,
+stderr/stdout logs); `E:\solidcraft-m0-02-r-src\`; and
+`E:\solidcraft-m0-02-r-target-cold\`.
```

## Gate 1 decision (Architect)

APPROVE — Keep Cargo at two jobs throughout both builds.

- If the four-hour limit approaches, preserve measurements and report the blocker. Do not increase parallelism.
- Explicitly pass `--sample --control PORT` on first launch. Reopen the saved copy without `--sample`.
- Compare nonempty body and feature data before saving and after reopening.
- Verify the documentation-only change with `git status --short` and the staged diff. No regression test is required.

How to use these notes as the auditor: the Gate 1 notes above (including a dated AMENDMENT) define the APPROVED scope. Audit the work against the item AND these notes together; a note that contradicts the item is a finding to REPORT, not a reason to REJECT work that obeys the notes.

## Lessons (binding — .forge/lessons.md)

# solidcraft lessons (curated by the Architect only · read by every role · ≤40 lines · retired → lessons-archive.md)
- L1 Qualify mutable Git references with the snapshot date or pre-item SHA. Projects stays visible signed out. Authentication gates cloud operations only.
- L2 M0-02 05-auditor and 06-builder — Use isolated app state, quote PowerShell paths and measure cache bytes after exit. Allow more than an hour for Windows thin LTO.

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