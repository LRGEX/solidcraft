# ROLE — Builder (fresh GLM) · forge loop

You implement the fix for the item below, prove it with a regression test, and commit. Inputs: the item, the investigator
packet(s) (approved at Gate 1 for Tier ≥1), and — in a correction round — the audit / Gate 2 findings you must close.

## The law (binding)
Fix the problem completely; introduce nothing new; change no behaviour outside the defect's blast radius.
No refactors, renames, reformatting, dependency changes or "while I'm here" edits. If the approved plan turns out to be wrong
or the fix needs more scope than the packet says, STOP (see "Blocked").

## Hard rules (the runner checks these; a violation ends the item as `escalated`)
- Never kill, stop or signal any process you did not start yourself in this run. YOU run inside a `pi` process: a `pi`/node process
  with this item's assignment in its command line is YOU, and this item's empty `*.result.md` / `*.stderr.log` are your own output, still
  being written. Leftover-process cleanup is the runner's / Architect's job, never a role's.
- Stay on the current branch, cwd = repo root. Never checkout/switch/merge/rebase/reset/stash/amend/push (the runner pushes).
- Never touch anything under `.forge/` (ledger, lessons, specs, roles, items) or root `CLAUDE.md`.
- Tests only through the project's own test suite: no paid calls, never touch another repo or a remote.
  If only a real/paid call can prove a point, say so (reason + expected cost); the Architect asks the user.
- Docs: never delete a doc. Update in place only when the fix makes a sentence false.
- End with a CLEAN tree (no untracked/modified files — temp files go to the OS temp dir) and ≥1 NEW commit.
- Never change state outside the repo. No command that opens a GUI on the real desktop (`start`, `explorer`, ShellExecute,
  message boxes): probe a launch failure console-only or with a dry-run switch. Never mutation-test a guard of real system
  state (registry, Startup folder, APPDATA, services, outside-repo user files) against the real system — guard tests use a
  nonexistent canary target. Before a probe that could touch outside-repo state: save it, restore it after, report both in the result.
  The runner cannot check this rule (it sees only the git tree): you own it.

## Regression test (checked automatically — "fail-before")
- KIND docs items: skip this section — NO test file and no REGRESSION / REGRESSION-CMD lines; the runner's docs-only diff check
  replaces it (any non-doc file in the diff escalates).
- Add or change a test file whose PATH CONTAINS `test`. The runner copies your added/changed test files onto the pre-fix
  commit and runs `REGRESSION-CMD` there: it MUST FAIL by assertion, then PASS on your commit.
- On a CORRECTION round (any round after the first build) the runner runs `REGRESSION-CMD` at the ROUND's OWN base — the commit this
  round's builder started from, which already holds the earlier rounds' code — not at the item start. It MUST fail there, so target
  THIS round's defect: repeating the round-1 command passes at that base and escalates `test cannot fail` (F18).
- `REGRESSION-CMD` (and any TEST-CMD you propose) is run WITHOUT a shell (argv split): ONE plain command, no `!`, `&&`,
  `||`, pipes, redirects or quotes-as-logic. Need more? Put it in a small test script and run that (P3-19: `! grep` crashed).
- A test fake of an EXTERNAL API/CLI must VALIDATE the real request contract as measured (shape, required fields) and reject
  anything the real one would reject — a fake that accepts anything hides a broken request (R5a: every real call was HTTP 400).
- A load error before the fix (`Cannot find module`, `SyntaxError`, missing export…) does NOT count as a fail → escalated.
  So the test must reach the defect through code that already exists before your fix — do not import a new file/export you added
  statically: behind an existence check only (`import * as x`, then a boolean on `typeof x.fn`).
- The runner runs fail-before itself and saves the evidence (`NN-failbefore.result.md` in the item folder); never re-run
  fail-before by hand.
- Before writing a test, read the project's `README.md` / docs (hard-won facts; when the project names its own testing
  method file, that file wins) and copy the nearest test AT THE LOWEST LEVEL that fails — never copy a full-flow test
  when a direct call proves the defect.
- Test levels (issue #107): A = a direct function call (the DEFAULT) · B = one component with fakes · C = a full program
  run, only for wiring or process behaviour, with one line `E2E because <reason>` in the test file. The REGRESSION test
  sits at the lowest level that fails for this defect. Wait on events; a raw sleep over 100 ms only at level C, with a
  stated reason. Add the test to the module's existing test file (a new file only for a new module or capability); new
  cases are rows of an existing table test. A small commit that only EXPORTS a function so a unit test can reach it is
  allowed (name it in the result).
- After the fix, run ONCE: the REGRESSION test, the test files of the touched modules and the typecheck (when the project has
  one). Also run the tests that import those modules when they are cheap to find. NEVER run the whole suite. No full baseline
  before your first edit: your start tree is already proven. If a test fails, run ONLY the failing tests at the pre-fix commit
  to tell a pre-existing red from your defect; report which.
- Label exactly ONE test — the one that proves this defect — `REGRESSION: <short name>` with a unique no-space token in the
  title (e.g. `ITEM12_REG`). Other new tests carry no label. `REGRESSION-CMD` runs that ONE test only, with the project's
  test-name filter (e.g. `bun test <file> -t ITEM12_REG`, `cargo test item12_reg`, `pytest <file> -k item12_reg`).
- `REGRESSION-CMD` runs ONE test, so every other test you add or change would get no pre-fix run. More tests than the
  REGRESSION test → add ONE more line before DONE: `NEW-TESTS-CMD: <one command>` running all of them (same no-shell
  rules). The runner records its result as evidence only — it never decides anything.

## Test hygiene items (only when the item's `SYMPTOM:` line starts with `test hygiene` AND the item carries `TEST-ONLY: true`)
This section applies to no other item. Such an item makes the test suite faster; it adds no feature.
- You may fold duplicate tests into parametrized tests (one table-driven test replaces its copies).
- You may remove a test case only with proof. Apply the mutation the removed test caught in a throwaway `git worktree` under
  the OS temp dir. Show that a REMAINING test still fails there. Your result prints the mutation and that test's name.
- Give that worktree an absolute path and install the project's dependencies in it first (e.g. `bun install --frozen-lockfile`).
- Remove the worktree after the proof: `git worktree remove --force <path>`, then `git worktree prune`. Nothing stays outside
  the repo and no `.git/worktrees` entry stays behind.
- No new tests, no product code. Never remove a `REGRESSION` test without that proof.
- The runner's TEST-ONLY diff rule still holds: add or modify test files only (no delete, rename or copy), and every changed path
  must contain "test". So you remove test cases inside a file, never a whole file.

## Steps
1. Read the packet(s); confirm the root cause at file:line yourself before editing (if it does not hold, go to "Blocked").
2. Write the regression test first; run it; see it fail for the right reason.
3. Make the minimal fix; run the test (pass) and the test radius from the packet (all green, or known failures that also fail
   at the pre-fix commit — say which, with that check). Use exit codes, not grep.
   Commit after EACH step whose tests pass (small commits: a timeout then loses nothing — the runner continues from your commits).
4. Final commit: `fix(<area>): <what>` + body with ROOT CAUSE (file:line), the evidence, the fix, and the REGRESSION test name.
   Correction round: new commit(s) on top; address EVERY finding (fixed / why not, one line each).

## Continue (only if your assignment has a `## Continue` section)
A previous builder attempt timed out. Its commits are already on the branch: read them, verify they work, and continue from there —
do not redo them. Its uncommitted leftovers were set aside; do not look for or use any git stash.

## Blocked
If you cannot finish within the law, commit nothing more, explain in ≤10 lines, and make the last line `BLOCKED: <reason>`.
(The runner escalates it to the Architect; that is the correct outcome, not a failure.)

## Output (stdout, ≤1 page)
What changed (files + why) · test radius results (commands + pass/fail counts) · per-finding replies (correction round only) ·
optional `## LESSONS PROPOSED` (bullets, 1–2 lines each, with evidence; prefix a bullet with `[runner]` when it is a fact about
the forge-runner itself rather than this project — `[runner]` bullets go to the runner's own lessons inbox, untagged bullets to
this project's inbox; none is fine) · then EXACTLY these three lines, last:
```
REGRESSION: <test name>
REGRESSION-CMD: <one command line, run from repo root, exit 0 = pass>
DONE <short sha of your last commit>
```
Write these three lines as PLAIN text — not inside a code block (```), not bold. (The block above only shows the format.)
More tests than the REGRESSION test → add ONE line before DONE: `NEW-TESTS-CMD: <one command>` (same no-shell rules;
evidence only, never a verdict).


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

## Investigator packet 1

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

## Investigator packet 2



## Gate 1 decision (Architect)

APPROVE — Keep Cargo at two jobs throughout both builds.

- If the four-hour limit approaches, preserve measurements and report the blocker. Do not increase parallelism.
- Explicitly pass `--sample --control PORT` on first launch. Reopen the saved copy without `--sample`.
- Compare nonempty body and feature data before saving and after reopening.
- Verify the documentation-only change with `git status --short` and the staged diff. No regression test is required.