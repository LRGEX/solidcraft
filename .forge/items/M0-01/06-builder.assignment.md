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

ITEM: M0-01 — Pin the Windows fork baseline and document where cloud integration belongs
TIER: 1
KIND: docs
USER-SPEC: .forge/cloud-spec.md (locked 2026-12-18)
GATE-EFFORT: medium
SYMPTOM: The fork needs a reproducible starting point and a written boundary for local changes.

Create docs/cloud/fork-baseline.md only. Verify dbdaf90bae72c43232a34de54225f803f116dc90 against local main, origin/main and cached upstream/main with git ancestry checks. Record immutable SHAs, remote roles, local verification commands, Windows build entry point and isolation rules from the lock. Identify later work explicitly. Do not claim a successful build. No network or remote operations by roles.

Read .forge/cloud-spec.md and AGENTS.md. Work on the fork only. No upstream writes, issues, PRs, pushes or Forge edits by roles. Leave Git publication to the runner.

## Lessons (binding — .forge/lessons.md)

# solidcraft lessons (curated by the Architect only · read by every role · ≤40 lines · retired → lessons-archive.md)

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
M0-01 — Pin the Windows fork baseline and document where cloud integration belongs · TIER 1 · KIND docs

SYMPTOM
Missing deliverable (docs task, not a runtime bug). MEASURED: `ls -la docs/cloud` exits 2: `No such file or directory`; `git status --porcelain` shows only pre-existing untracked `.forge/items/M0-01/*`, `.forge/runner.lock`; HEAD `961668d8fd36bd27748856429efd7d99c0f1877c` on `dev`. No `docs/cloud/fork-baseline.md` exists.

ROOT CAUSE
Document absent; baseline facts exist only in Git and `.forge/cloud-spec.md`. MEASURED with Git:
- `git rev-parse main origin/main upstream/main` → `dbdaf90bae72c43232a34de54225f803f116dc90`, `dbdaf90bae72c43232a34de54225f803f116dc90`, `e9b7d4e95d5f8b7b14340bd4392707bfa109b595`.
- `git merge-base --is-ancestor dbdaf90... main` / `origin/main` / `upstream/main` → all exit 0. `git merge-base main upstream/main` = `dbdaf90...`; `git rev-list --count dbdaf90..upstream/main` = 10, reverse = 0. So baseline equals local `main` and `origin/main`, is an ancestor (10 commits behind) of cached `upstream/main`, and `dev` is 3 commits ahead of it (`git merge-base main dev` = `dbdaf90...`; `git log --oneline main..dev` lists 3 Forge/spec commits).
- `git remote -v`: `origin https://github.com/LRGEX/solidcraft.git` (fork, fetch/push); `upstream https://github.com/tangency-labs/solidcraft.git` (fetch/push URL configured, but policy is read-only — never push upstream).
- Windows build entry point at baseline, MEASURED via `git show dbdaf90:docs/building.md`: line 28 `Windows builds: cargo xwin build --release --target x86_64-pc-windows-msvc -p solidcraft`. Release packaging entry point is `packaging/windows/package.ps1` (`-Arch x64`, header lines 1–39; native MSVC build starts line 72 onward).
- Integration boundaries and isolation rules in `.forge/cloud-spec.md`: lines 22–26 (desktop integration in documented upstream files; independent Rust crates; provider interface; change register); 52–54 (LRGEX only, dev vs main, read-only upstream fetches/rehearsals, never upstream issues/PRs/comments/push, scheduled checks only, preserve ancestry/no reset); 58–64 (trusted candidate, no write credentials in candidate jobs, disposable read-only runners, no prod credentials, isolated caches, pinned actions, separate real-provider tests, recovery drill). Also ledger/CLAUDE: no Forge edits.

INVESTIGATOR AGREEMENT
single investigator

PLAN + TEST RADIUS
- Create only `docs/cloud/fork-baseline.md` (new file). Record immutable full SHAs: fork baseline `dbdaf90bae72c43232a34de54225f803f116dc90` (local `main` = `origin/main`), cached `upstream/main` `e9b7d4e95d5f8b7b14340bd4392707bfa109b595` (baseline ancestor, 10 ahead), `dev` `961668d8fd36bd27748856429efd7d99c0f1877c` (3 commits on baseline), plus remote names/URLs/roles.
- Include local-only verification commands/results: `git rev-parse --verify main^{commit} origin/main^{commit} upstream/main^{commit}`, `git merge-base --is-ancestor ...`, `git merge-base main upstream/main`, `git rev-list --count ...`, `git remote -v`, `git status --porcelain`. State cached `upstream/main` may be stale; no fetch/network by roles.
- Record Windows build entry point from `docs/building.md:28` and packaging script `packaging/windows/package.ps1`, explicitly marked "not built here; build/launch measurements belong to M0-02 `docs/cloud/windows-baseline.md`".
- Record isolation rules and integration boundaries from `.forge/cloud-spec.md:22-26,52-64`, ledger/CLAUDE: fork-only, no upstream writes/issues/PRs/comments/pushes, no network/remote operations by roles, no Forge edits, isolated disposable rehearsals/caches/pinned actions, scheduled checks only, preserve ancestry/no reset/duplicate patches, maintain change register.
- Identify later work explicitly: M0-02 `docs/cloud/windows-baseline.md`; M0-03 `docs/cloud/integration.md`; M0-04 permanent boundaries/OneDrive interface; M0-05 GLB/thumbnail proof; M0-06 change register/regression; M0-07 `docs/cloud/merge-rehearsal.md`; M0-08 maintenance/installer. REGRESSION: NO test file — KIND docs; verification command `git diff --name-status -M`, expected only `A	docs/cloud/fork-baseline.md` (runner bookkeeping untracked). No existing suites affected; no test/cargo run needed.

ALTERNATIVES CONSIDERED
- Put boundary content in `docs/cloud/integration.md` now — rejected: M0-03 owns that file/item, and M0-01 permits only `docs/cloud/fork-baseline.md`.
- Pin `dev` HEAD `961668d8fd` or merge upstream `e9b7d4e95d` — rejected: spec pins stable `main`; `dev` contains Forge scaffolding and upstream head is 10 commits ahead awaiting normal candidate process.

RISK / BLAST RADIUS
Only a new markdown file; no code, build, config, generated doc, schema, or existing file changes. Must NOT modify `.forge/`, ledger, spec, or existing docs; must NOT run git fetch/push or claim a successful build; upstream remote push URL exists in config but must be documented as policy read-only, not as permitted write.

QUESTION FOR ARCHITECT
For "Windows build entry point", should `fork-baseline.md` name only the documented cross-compile command `docs/building.md:28` (`cargo xwin build ...`) or also list native Windows release packaging `packaging/windows/package.ps1 -Arch x64` (default in plan: list both, with M0-02 owning actual build evidence)?

## LESSONS PROPOSED
- M0 baseline `dbdaf90` equals local `main` and `origin/main`, is ancestor of cached `upstream/main` `e9b7d4e95d` (10 commits ahead), while `dev` is 3 Forge/spec commits ahead; verify with `merge-base --is-ancestor` before relying on remote refs.
- `docs/building.md:28` names `cargo xwin build --release --target x86_64-pc-windows-msvc -p solidcraft`; native Windows release packaging also exists at `packaging/windows/package.ps1` (`-Arch x64`), and `rust-toolchain.toml` pins 1.99.1 while `Cargo.toml` rust-version is 1.98.

## Gate 1 decision (Architect)

APPROVE — Include both the documented Windows cross-build command and native MSVC packaging entry point. Reserve build and launch evidence for M0-02.

Correct the verification commands before documenting them. Run `git rev-parse --verify` separately for each ref. Use `git status --porcelain --untracked-files=all` to verify the new file before runner staging, since `git diff` alone omits untracked files.

Preserve the locked Sunday schedule and manual-request exception. No network operations, Forge edits, or Cargo tests are needed for this documentation-only item.

## Correction required (audit/gate2 REJECT)

Latest audit verdict:
Q1 — Does it fix the item completely? **PASS**

Claim verified independently from code and git state at HEAD `7245fc8ac9`:

- **Single-file scope**: `git show --stat 7245fc8` and `git diff --name-status 961668d8..7245fc8` show only `A docs/cloud/fork-baseline.md` (140 lines). No Forge files, no code, no deps.
- **Baseline ancestry (item requirement)**: `dbdaf90bae72c43232a34de54225f803f116dc90` resolves to `main` and `origin/main`; `git merge-base --is-ancestor` returns 0 against `main`, `origin/main`, and cached `upstream/main` (`e9b7d4e95d5f8b7b14340bd4392707bfa109b595`), matching the doc's SHAs and table. `merge-base main upstream/main` = `dbdaf90…`; count `dbdaf90..upstream/main` = 10, reverse 0 — matches the doc.
- **Remote roles**: `git remote -v` matches both URLs in the doc's table, including the configured `upstream` push URL and the read-only policy note.
- **Locked rules**: fork-only work, `dev`/`main` roles, upstream read-only, no Forge edits, runner publication, save independence, Rust crate boundaries, storage-provider interface/opaque IDs/capability checks, change register, candidate-from-`main` normal merge, Sunday 03:17 Riyadh `17 0 * * 0` **or manual request**/no other polling, tag→SHA resolution, disposable runners/no prod creds/pinned actions/GitHub App token, real-provider tests separate, auto-merge conditions, no ours/theirs, last installer/index backup/recovery — all present in `.forge/cloud-spec.md` and faithfully carried in the doc.
- **Gate 1 notes obeyed**: both Windows build entry points present — `cargo xwin build --release --target x86_64-pc-windows-msvc -p solidcraft` matches `docs/building.md:28` verbatim; `pwsh packaging/windows/package.ps1 -Arch x64` matches the script's default `-Arch x64` and line 89 cargo build of app/CLI/launcher. Rust `1.99.1` (`rust-toolchain.toml:6`) and `Cargo.toml:12` `rust-version = "1.98"` are accurate. `git rev-parse --verify` is run separately per ref; `git status --porcelain --untracked-files=all` added with the rationale about untracked files.
- **No build claim**: document states "records no build or launch result" and "documented entry points only; this baseline was not built here"; reserves evidence for M0-02. Later work M0-02…M0-08 enumerated.

Test commands + results: none applicable (docs-only item, no test files in the diff, no fail-before artifact present in the item folder; no Cargo tests needed per Gate 1).

Test-quality note: N/A — no tests added or changed; docs-only pin with no fake/mock surface.

Q2 — Does it introduce anything?

- **blocker**: none.
- **major**: none.
- **minor**:
  1. `dev` is listed in the "Immutable baseline SHAs" table at `961668d8…` with "3 commits ahead of the baseline", but the document's own commit `7245fc8` advances `dev` to 4 commits ahead. Consequently, running the documented verification commands now (`git rev-parse dev`, `git log --oneline main..dev`) does not reproduce the recorded value/text. Suggest labelling the row as pre-M0-01 `dev` or dropping `dev` from the immutable table (a branch tip is not immutable).
  2. The doc captures the integration and fork-maintenance boundaries well, but omits the lock's "Release boundary" UI constraints (keep SolidCraft branding, always-on, no toggle/compile-out/new workspace/title-bar additions/custom widgets). Optional completeness only; the item's "isolation rules" request is satisfied.

## LESSONS PROPOSED
- In a pin/baseline doc authored on the same branch it cites, a row for that mutable branch ref (`dev`) can never match after the doc's own commit lands; record branch pins as "before this commit" or exclude them from an "immutable" table.

VERDICT: ACCEPT

Reason: gate2 REJECT: The isolation rules contradict the locked specification by requiring cloud operations to be exposed only when signed in. Keep Projects permanently visible and require sign-in only to perform cloud operations. [decision 05]