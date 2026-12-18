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

ITEM: M0-02 — Build and launch the untouched Windows app and measure cold and incremental builds
TIER: 1
KIND: docs
USER-SPEC: .forge/cloud-spec.md (locked 2026-12-18)
GATE-EFFORT: medium
SYMPTOM: Build cost and launch viability are unknown.

Record commands, toolchain, hardware, timings, peak memory and cache bytes in docs/cloud/windows-baseline.md. Use an isolated target and pinned source. Never delete user caches. Verify local sample open, save and reopen on a copy. Follow agent-tools and performance skills. Report blockers honestly.

Read .forge/cloud-spec.md and AGENTS.md. Work on the fork only. No upstream writes, issues, PRs, pushes or Forge edits by roles. Leave Git publication to the runner.

Measure only in the builder phase. The investigator should identify the commands and constraints without compiling. Do not start a competing build during cargo xtask ci. Check free space and process load before measurement. Use a fresh isolated target on E:, bounded jobs, and short progress checks to avoid watchdog expiry. No cache deletion, installer publication or changes to the pinned sources. Keep launch tokens out of all logs. Record missing evidence as a blocker.

## Lessons (binding — .forge/lessons.md)

# solidcraft lessons (curated by the Architect only · read by every role · ≤40 lines · retired → lessons-archive.md)
- L1 Qualify mutable Git references with the snapshot date or pre-item SHA. Projects stays visible signed out. Authentication gates cloud operations only.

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
M0-02 — Build and launch the untouched Windows app and measure cold and incremental builds · Tier 1 · KIND: docs

SYMPTOM
The build/launch/memory baseline does not exist and cannot be measured while CI is active.
MEASURED: `ls docs/cloud/windows-baseline.md` → `ls: cannot access ...: No such file or directory`, exit 2.
MEASURED: `docs/cloud/fork-baseline.md:65-66` says "These are documented entry points only; this baseline was not built here. Build and launch measurements belong to M0-02 (`docs/cloud/windows-baseline.md`)."
MEASURED at investigation time (2026-12-18 ~04:27 +03:00): `cargo xtask ci` is running (`cargo.exe` PIDs 31820/39668 since 04:07:17; child `cargo check --workspace --all-targets --profile ci` PID 26504 and `cargo clippy ...` PID 29380), so measuring now would compete with CI. Another project's builder is also running (Ulanzi), adding load.
MEASURED environment: Windows 11 Pro 10.0.26300 build 26300, AMD Ryzen 9 3950X 16-Core/32 logical CPUs, 31.9 GB RAM; `rustc`/`cargo` 1.99.1 (rustup active toolchain `1.99.1-x86_64-pc-windows-msvc` from `rust-toolchain.toml`), MSVC BuildTools 18.11.2, PowerShell 7.6.11; E: free 56,989,937,664 bytes (~53 GiB, 97% used), C: free 17,036,279,808 bytes; repo `target` is 1.9G and must be left untouched. `cargo-xwin`, .NET SDK, and `wix` are not installed.

ROOT CAUSE
M0-02's deliverable was reserved by M0-01 and never produced. MEASURED: `docs/cloud/fork-baseline.md:65-66,131-132`; `docs/cloud/windows-baseline.md` absent. The Windows build source exists (`docs/building.md:28` documents `cargo xwin build ...`; `packaging/windows/package.ps1:72-89` builds `solidcraft -p solidcraft-cli --bins --target x86_64-pc-windows-msvc` with `+crt-static`), but local toolchain lacks `cargo-xwin` and .NET/WiX, while MSVC Rust is installed; use the native MSVC build equivalent for measurements. Hazard MEASURED: `tools/windows-startup-smoke.ps1:38-39` and `tools/windows-resize-smoke.ps1:120-121` run `Remove-Item -Recurse -Force` on real `%APPDATA%\SolidCraft\data`; do not run them for the baseline. Isolation hooks exist: `SOLIDCRAFT_SETTINGS_DIR` (`apps/solidcraft/src/lib.rs:1749`), `SOLIDCRAFT_RECOVERY_DIR` (`crates/engine/src/recovery.rs:32`), `SOLIDCRAFT_CRASH_DIR` (`crates/engine/src/crash.rs:194`), `SOLIDCRAFT_CONTROL_DIR` (`docs/control-protocol.md:504`), plus child `LOCALAPPDATA`. Token rules: `docs/control-protocol.md:494-532`; never log the token.

INVESTIGATOR AGREEMENT
single investigator

PLAN + TEST RADIUS
- Add only `docs/cloud/windows-baseline.md`; record date/time, pinned source SHA `ac08cb909a83e9554571e2b2eb8ff13992852aaa` (+ tree hash, clean tracked tree), builder-time hardware/toolchain/disk free bytes and preflight process list/load. Wait until no `cargo xtask ci`/competing cargo/rustc is running; never kill processes.
- Prepare a scratch source copy of the pinned commit with `git archive HEAD` outside the repo (or as Architect directs) so an incremental comment-only edit never touches repo sources; use a fresh isolated target `E:\solidcraft-m0-02-target` (never delete any cache or repo `target`).
- Cold build from the pinned tree/copy: `CARGO_TARGET_DIR=E:\solidcraft-m0-02-target CARGO_BUILD_JOBS=8 cargo build --release --locked --offline --target x86_64-pc-windows-msvc -p solidcraft` (bounded jobs; run in background with log, poll every 30–60 s). Record wall-clock, exit code, peak process-tree WorkingSet/PrivateMemory by PowerShell polling of `cargo/rustc/link/rust-lld`, target bytes, exe path/size.
- Launch verification: direct `System.Diagnostics.ProcessStartInfo` with `UseShellExecute=false`, child-only env (`SOLIDCRAFT_SETTINGS_DIR`, `SOLIDCRAFT_RECOVERY_DIR`, `SOLIDCRAFT_CRASH_DIR`, `SOLIDCRAFT_CONTROL_DIR`, scratch `LOCALAPPDATA`, `SOLIDCRAFT_WATCHDOG=0`), args `--sample --control <free port>`; read token from scratch token file/in-process token and never print it. Assert `document.list` shows Sample Plate, `file.save_as` to a temp `.sc` copy, quit cleanly, relaunch on the copy and assert `document.list` path/name and `document.inspect` bodies/features are intact; no `windows-*-smoke.ps1`.
- Incremental measurement: comment-only edit in the scratch source copy (record path/diff), rerun the same build/target; record wall-clock, peak memory, delta bytes and executable size. Write measured results in `docs/cloud/windows-baseline.md`; record missing evidence (installer/WiX not measured, `cargo-xwin` absent, any launch/window failure) as blockers. REGRESSION: NO test file — KIND docs; verification command: `git diff --name-status -M` (expected only `A	docs/cloud/windows-baseline.md`). Existing suites: none affected; no test run needed.

ALTERNATIVES CONSIDERED
- Run `tools/windows-startup-smoke.ps1` / `windows-resize-smoke.ps1` for launch checks: rejected because both delete real `%APPDATA%\SolidCraft\data` (measured `:38-39`/`:120-121`), violating isolation/no-delete rules; direct control-channel harness with isolated env is required.
- Measure `pwsh packaging/windows/package.ps1 -Arch x64`: rejected because .NET SDK/WiX are absent and installer publication is excluded; direct native MSVC app build is the item's target, with packaging limitation documented.

RISK / BLAST RADIUS
Measurements must not modify pinned sources, `Cargo.lock`, repo `target`, or any user cache; only `docs/cloud/windows-baseline.md` may change in the repo. Cargo may touch shared registry cache metadata naturally (never delete it). Do not leave app/cargo processes running, do not publish installers, do not include launch tokens or private paths in logs/doc, and report any unavailable GPU/window/WiX/network blocker instead of inventing values.

QUESTION FOR ARCHITECT
For the incremental timing, is a `git archive` scratch copy of pinned HEAD with a comment-only edit outside the repo acceptable (recommended to keep repo sources untouched), or must the incremental measurement be only a no-op rebuild in the repo?

## LESSONS PROPOSED
- Never reuse `tools/windows-startup-smoke.ps1` or `tools/windows-resize-smoke.ps1` for isolated manual launches: both delete real `%APPDATA%\SolidCraft\data` (`:38-39`, `:120-121`); use `ProcessStartInfo` with `UseShellExecute=false` and `SOLIDCRAFT_SETTINGS_DIR`/`SOLIDCRAFT_RECOVERY_DIR`/`SOLIDCRAFT_CRASH_DIR`/`SOLIDCRAFT_CONTROL_DIR` plus scratch `LOCALAPPDATA`.
- On this host `cargo-xwin`, .NET SDK and WiX are absent while Rust 1.99.1 + MSVC BuildTools 18.11.2 are installed; use native `cargo build --release --locked --offline --target x86_64-pc-windows-msvc -p solidcraft`, and always check `Get-CimInstance Win32_Process` for `cargo xtask ci`/competing builds before timing.

## Gate 1 decision (Architect)

APPROVE — Use a scratch archive for both measurements.

- Archive the pinned release baseline `dbdaf90bae72c43232a34de54225f803f116dc90` explicitly. Record `ac08cb909a83` separately as the current dev revision.
- Measure the untouched cold build first, then apply a comment-only edit to a compiled Rust file in the scratch copy. Reuse the isolated target and confirm Cargo recompiles the affected crate. Label this a warm-cache rebuild and record whether compiler incremental compilation is enabled.
- Wait for competing builds to finish. Preserve all user caches, isolate application state, and keep launch tokens out of logs.
- Compare sample bodies and features before saving and after reopening. Record missing evidence as a blocker.
- Verify the documentation-only change with `git status --short`, which includes untracked files. No new regression test is required.

## Correction required (audit/gate2 REJECT)

Latest audit verdict:
## Q1 — Does it fix the item completely? **FAIL**

**Claim:** the single added `docs/cloud/windows-baseline.md` records the M0-02 cold-build/launch/incremental baseline, with blockers where measurement did not finish.

**Evidence:**

- **Scope/diff:** `git diff --name-status ac08cb909a83..d26cba0896d4` = `A docs/cloud/windows-baseline.md` only; commit `d26cba0896` is single-file; `git status --short` shows the tracked tree clean (only runner-owned `.forge` untracked). No product code, no Forge edits, no deps.
- **Pinned source verified:** `dbdaf90…^{tree}` = `19369fcdc40b99cfafea40ff90b0b5240d3d9bf0` (matches `windows-baseline.md:3-5`); scratch `E:\solidcraft-m0-02-src` has 19,517 files = `git ls-tree -r dbdaf90` count, sampled `Cargo.toml`, `Cargo.lock`, `apps/solidcraft/src/lib.rs` match the pinned blobs modulo the host's `core.autocrlf=true` conversion; no file modified after extraction (no comment-only edit applied). Repo `target/` has no files newer than 05:30, so it was not touched.
- **Environment claims verified:** OS/RAM/CPU match (`windows-baseline.md:15-16`); `rustc`/`cargo` 1.99.1, Git 2.55.0.windows.3, PowerShell 7.6.11, VS Build Tools 18.11.2 match (`:17-19`); `dotnet --list-sdks` empty (no SDK), `cargo-xwin` and `wix` absent; no `cargo`/`rustc`/`rust-lld` process running now.
- **Partial state verified:** `E:\solidcraft-m0-02-target-cold` exists, 12,047,420,122 bytes / 7,355 files, no `solidcraft.exe`; dependency rlibs exist (e.g. `libsolidcraft_doc…rlib` 05:55, `libsolidcraft_ui_egui…rlib` 06:10) and late `.rcgu.o` LTO object files were written through 06:27:04 — consistent with `windows-baseline.md:39-48` that the final binary was still linking when stopped.
- **Why it fails:** the item and Gate 1 require: complete untouched cold build, then comment-only edit + warm-cache rebuild on the same target, and local sample open/save/reopen verification with body/feature comparison. `windows-baseline.md:52-71` records all three as **blocked**: no completed cold-build wall-clock/exit code, no executable, no launch check, no incremental timing. The stated cause is the builder session limit (`state.json`: builder 03 killed at 3600 s; builder 04 ran the build from 05:34:19 to ~06:27, ~52 min, then stopped before the 3600 s session end), not an absent tool. Recording the blocker honestly follows the note, but leaving the entire measurement/launch deliverable unmeasured means the item's symptom ("Build cost and launch viability are unknown") is still unresolved. The preserved 12 GB target makes a continuation/longer-session run feasible.

**Test commands + results:** none applicable — docs-only item, no test files in the diff, no `NN-failbefore.result.md` present, Gate 1 states no new regression test required. Commands run (read-only): `git diff/status/show/ls-tree`, `git show …:file` hash/cmp, `find`/`du` on scratch dirs, `Get-CimInstance Win32_Process`, toolchain/OS probes above. No mutations, no network, no GUI.

**Test-quality note:** N/A — no tests, fakes or mocks added or changed.

## Q2 — Does it introduce anything?

- **Blocker:** item not fixed — cold-build completion/exit code, launch/save/reopen verification and warm-cache rebuild are all missing (`docs/cloud/windows-baseline.md:39-71`), with the blocker being the 3600 s builder session limit rather than a missing toolchain.
- **Major:** none beyond the incomplete deliverable. Behaviour/scope otherwise clean; no protection violations found.
- **Minor:**
  1. `windows-baseline.md:31-33`: the recorded command is not directly runnable as written in the shown `sh` fence (`CARGO_TARGET_DIR=E:\...` — unquoted backslashes are eaten by POSIX shell) nor in PowerShell (POSIX env-assignment prefix); quote the Windows path or record the PowerShell form actually used.
  2. `windows-baseline.md:44-45` records the target snapshot at 06:25:34 (12,309,710,050 bytes / 7,349 files), but the stopped final state is 12,047,420,122 bytes / 7,355 files (files written through 06:27:04); record the final cache bytes after stopping.
  3. Peak working-set/private-bytes figures (`:42-43`) have no saved raw sample/log in the item folder, so they cannot be independently checked.

## LESSONS PROPOSED
- [runner] Cold release LTO builds of this workspace exceed a 3600 s builder session (~52 min and still linking the app binary); a measurement item needs a longer builder timeout or resumable builder sessions that reuse the isolated target, or the build is guaranteed to report blocker-only. Evidence: `.forge/items/M0-02/state.json` (builder 03 kill 3600 s; builder 04 stopped at ~52 min), `E:\solidcraft-m0-02-target-cold` partial target.
- In a baseline doc, record the exact shell/quoting used for each measurement command, and snapshot target/cache bytes after the build is stopped, not while it is still writing. Evidence: `docs/cloud/windows-baseline.md:31-33,44-45` vs final target 12,047,420,122 bytes / 7,355 files.

VERDICT: REJECT: incomplete fix — cold build, launch open/save/reopen verification and warm-cache rebuild were not completed or measured; the session-timeout blocker is recorded honestly but the item's core evidence is still missing.

Reason: audit REJECT: incomplete fix — cold build, launch open/save/reopen verification and warm-cache rebuild were not completed or measured; the session-timeout blocker is recorded honestly but the item's core evidence is still missing.