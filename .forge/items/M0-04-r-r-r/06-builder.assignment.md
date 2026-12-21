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

ITEM: M0-04-r-r-r — Verify the cloud observers with a Rust regression loaded by the original desktop test suite
TIER: 2
KIND: code
USER-SPEC: .forge/cloud-spec.md (locked 2026-12-18)
GATE-EFFORT: medium
TEST-CMD: cargo test --locked --profile ci -j 2 -p solidcraft-cloud --lib
TEST-CMD: cargo test --locked --profile ci -j 2 -p solidcraft-ui-egui --lib -- save_job:: file_load:: control:: cloud:: control_job:: file_load_ui_tests::
TEST-CMD: cargo test --locked --profile ci -j 2 -p solidcraft-engine --lib -- an_assembly_file_links_a_part_file design_link:: component_link::
TEST-CMD: cargo check --locked --profile ci -j 2 -p solidcraft --all-targets
TEST-CMD: cargo test --locked --profile ci -j 2 -p solidcraft-doc --lib a_closed_control_spline_design_saves_and_reopens_unchanged
TEST-CMD: cargo xtask layers
TEST-CMD: cargo xtask skills
TEST-CMD: cargo xtask wasm
NEW-CODE: true
SYMPTOM: The desktop needs a permanent integration boundary independent of provider types.

Use the reviewed hook map. Keep a small Rust boundary with provider-neutral IDs, capability reporting and a fake for tests. Wire desktop unconditionally. Preserve offline account-free local use and wasm builds. No removable cloud switch, network login, placeholder UI or extra providers. Verify dependency direction and local save behavior.

Read .forge/cloud-spec.md and AGENTS.md. Work on the fork only. No upstream writes, issues, PRs, pushes or Forge edits by roles. Leave Git publication to the runner.
Use one Layer 0 crate named solidcraft-cloud with a signed-out onedrive module behind the provider-neutral interface. Keep desktop integration unconditional.

Architect review of docs/cloud/integration.md and M0-03 Gate 2: keep observer dispatch independent of DocumentWatch subscriptions. Use the existing save and open completion paths. Exercise signed-out local behavior with a fake recorder and no subscribers. Require one notification per success for active, off-screen, closed-tab (save_job.rs:374), asynchronous Save All adoption (:753), synchronous Save All posting (:1008) and programmatic saves. Verify zero notifications and preserved dirty state on failure. Cover successful linked open, missing links and failed opens. Observer failure must leave local results unchanged. Keep I/O off the UI thread. Use existing test modules. Check actual filtered test counts and revise scope at Gate 1 if needed. Leave preview generation to M0-05.


Carry forward both Gate 1 decisions from M0-04 and the test plan in 03-investigator.result.md. Include both regression tests in crates/ui-egui/src/cloud/tests.rs under cloud::tests:
- unsubscribed_save_reaches_cloud_observer_once
- unsubscribed_background_control_save_notifies_cloud_observer_once

Exercise the separate post_background_saved path through a queued background control save with DocumentWatch unsubscribed. Check exactly one event per success, none on failure, and unchanged dirty state on failure. Cover the file import landing path and verify actual filtered test counts for every affected group. Verify the new crate is included in the wasm guard. Keep existing checks. Use two Cargo jobs for guards as well as focused builds to bound memory.





Recovery record: escalated/M0-04-r-r at e13b40d90d. Builder only, review and reuse the complete implementation diff ca3490add3..e13b40d90d, including the linked_bodies: false fixture correction. Do not merge the record branch or use it as the pre-fix. See .forge/items/M0-04-r-r/02-gate1.decision.md, 04-builder.result.md and 05-failbefore.result.md. All eight checks remain required. The prior investigator and auditors are evidence only.

The pre-fix Cargo invocation selected no tests. The project now copies Rust test files. The original lib.rs already declares file_load_ui_tests but does not declare cloud. Use the genuine existing importer regression in crates/ui-egui/src/file_load_ui_tests.rs as the primary REGRESSION. Keep the two save regressions above and verify both separately by exact name. Include all new tests in NEW-TESTS-CMD. Report the following exact primary command in the builder result:
REGRESSION: file_import_landing_notifies_cloud_observer_once
REGRESSION-CMD: cargo test --locked --profile ci -j 2 -p solidcraft-ui-egui --lib -- file_load_ui_tests::file_import_landing_notifies_cloud_observer_once --exact

Require one passing test after implementation. Verify the before evidence names the missing cloud module in the copied test, not unrelated errors. Report any zero-test filter as a blocker. Keep two Cargo jobs, monitor long compilations via short progress checks, preserve target/ci, commit verified steps and leave time for all guards. Do not change Forge.

## Lessons (binding — .forge/lessons.md)

# solidcraft lessons (curated by the Architect only · read by every role · ≤40 lines · retired → lessons-archive.md)
- L1 Qualify mutable Git references with the snapshot date or pre-item SHA. Projects stays visible signed out. Authentication gates cloud operations only.
- L2 M0-02 05-auditor and 06-builder — Use isolated app state, quote PowerShell paths and measure cache bytes after exit. Allow more than an hour for Windows thin LTO.
- L3 M0-02-r Gate 2 and docs/cloud/windows-baseline.md — Separate cold and warm release timings. Preserve the target. Capture exit codes immediately and verify sample counts from raw records.
- L4 M0-03 control.rs:156 and save_job.rs:374,753,1008 — DocumentWatch skips unsubscribed clients. Verify closed-tab, asynchronous and synchronous saves separately. Pin source citations to a commit.
- L5 M0-02b warm-monitor.csv and verification script — A release relink took 113 min 48 s. Use focused CI-profile checks for development. Wait for the expected document before inspecting a launch.
- L6 M0-04 Gate 1 and control.rs:2607 — Background control saves bypass post_design_saved_for. Cover control_job and file_load_ui_tests explicitly. Layer 0 additions require the wasm guard.
- L7 M0-04-r state.json and control_job.rs — Monitor long Cargo builds with short log checks. A failed background save must preserve dirty state even when it posts no event.
- L8 M0-04-r-r/05-failbefore.result.md — Confirm that a copied Rust regression is declared by the original module tree. Cargo can exit successfully with zero tests. Verify exact counts.
- L9 M0-04-r-r/04-builder.result.md — Missing-link fixtures must save linked_bodies: false. Check-only metadata does not replace compiled test artifacts.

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
M0-04-r-r-r — Verify the cloud observers with a Rust regression loaded by the original desktop test suite · Tier 2 · code · NEW-CODE true

SYMPTOM
MEASURED at HEAD `21e5c8048a` (forge/M0-04-r-r-r): deliverable absent — `ls crates/cloud` → “No such file or directory” (exit 2); `grep -n "^pub(crate) mod cloud;\|mod file_load_ui_tests;" crates/ui-egui/src/lib.rs` → only `328:mod file_load_ui_tests;`, no cloud module. The implementation exists only on `escalated/M0-04-r-r` at `e13b40d90d`. Prior fail-before (`.forge/items/M0-04-r-r/05-failbefore.result.md`) recorded `copied test files: -` and before exit 0 with zero tests. I did not re-run Cargo here (read-only role, RL8). Recorded on e13 (`04-builder.result.md`): cloud 3 passed; UI filter 324 passed/5 ignored; both named save regressions passed; layers/skills exit 0; four checks not run.

ROOT CAUSE
- Deliverable absent on the item branch; non-`.forge` tree at HEAD equals `ca3490add3` (MEASURED `git diff --name-status ca3490add3..HEAD -- . ':!.forge'` empty). Recovered diff `ca3490add3..e13b40d90d` is 16 files, +1154/−14, and applies cleanly: `git diff ca3490add3..e13b40d90d -- . ':!.forge' | git apply --check -` exit 0. e13 = `dada6adcfd` + `e13b40d90d`; `e13b40d90d` fixes the missing-link fixture with `linked_bodies: false` (`cloud/tests.rs:204-245`, only file touched, 5+/5−).
- Old fail-before selected zero tests because Rust test files were not copied. HEAD’s `.forge/runner.config.json` now has testPaths `(^|/)([^/]+_)?tests?[.]rs$` (MEASURED `grep -E` matches `crates/ui-egui/src/file_load_ui_tests.rs`) and loadErrorPatterns `error\[E0433\]: cannot find \`cloud\` in the crate root`. `lib.rs:328` already declares `#[cfg(test)] mod file_load_ui_tests;` while `cloud` is absent; the recovered diff appends `file_import_landing_notifies_cloud_observer_once` to that file (`e13 file_load_ui_tests.rs:3412`), referencing `crate::cloud::Recorder/Cloud/Origin` and `h.app.cloud`. MEASURED with rustc 1.99.1 on a temp snippet: `error[E0433]: cannot find \`cloud\` in the crate root` (exit 1) — exact configured pattern. So the copied test fails pre-fix by the missing cloud module, not unrelated errors.
- Observer mechanism at e13 (MEASURED source): `cloud::saved` runs before the `DocumentWatch` `subscribed()` early return at `control.rs:174` and `:2634`; `save_job.rs:374,747,1017` cover closed/off-screen, Save-All adoption and sync Save-All; programmatic saves use `lib.rs:2490`→`control.rs:149`; opens call `cloud::opened` at `file_load.rs:2831,3200`, `lib.rs:3161` (`file.import` maps to `Kind::Open`, `file_load.rs:1325`). Both required save regressions exist at `cloud/tests.rs:26,48`.

INVESTIGATOR AGREEMENT
single investigator

PLAN + TEST RADIUS
- Apply `git diff ca3490add3..e13b40d90d -- . ':!.forge'` to forge/M0-04-r-r-r; do not merge the record branch or touch `.forge`/Forge; keep all 16 files and the `linked_bodies: false` fixture fix. Commit explicit paths only; reuse `target/ci`, `-j 2`.
- Primary REGRESSION (level B, component with fakes/Harness): `file_import_landing_notifies_cloud_observer_once` — `crates/ui-egui/src/file_load_ui_tests.rs` — `cargo test --locked --profile ci -j 2 -p solidcraft-ui-egui --lib -- file_load_ui_tests::file_import_landing_notifies_cloud_observer_once --exact`. Require exactly 1 passed after; before evidence must show the missing cloud module; any zero-test filter is a blocker.
- Secondary named regressions (verify each separately by exact name, same command prefix): `cloud::tests::unsubscribed_save_reaches_cloud_observer_once`; `cloud::tests::unsubscribed_background_control_save_notifies_cloud_observer_once` (`crates/ui-egui/src/cloud/tests.rs`).
- NEW-TESTS-CMD must run all 17 new tests (3 `crates/cloud/src/tests.rs`, 11 `cloud::tests`, 2 `save_job`, 1 `file_load_ui_tests`) and report 17 passed; quote exact counts.
- Run all eight TEST-CMDs; expected e13 counts: cloud 3 passed; UI filter 324 passed/5 ignored (save_job 35, file_load 57, control 122, cloud 11, control_job 25, file_load_ui_tests 79 = 329); engine filter, `solidcraft --all-targets`, doc spline, xtask layers/skills/wasm must exit 0. Wasm guard includes `solidcraft-cloud`: `xtask/src/layers.rs` adds `("cloud", Layer(0))` and `wasm_check` (`xtask/src/main.rs:802-817`) selects every Layer/Shared crate.

ALTERNATIVES CONSIDERED
- Put the primary regression only in the new `cloud/tests.rs`: rejected — fail-before copies test paths, but the new cloud module/crate does not exist pre-fix, so that copied file is never compiled and the pre-fix run again selects zero tests (the M0-04-r-r failure).
- Merge or cherry-pick `escalated/M0-04-r-r` instead of applying the diff: rejected — recovery forbids merging the record branch; the diff applies cleanly and avoids importing record commits/`.forge` state.

RISK / BLAST RADIUS
16 files: new `crates/cloud/{Cargo.toml,src/{lib,fake,onedrive,tests}.rs}`, root `Cargo.toml`/`Cargo.lock`, `crates/ui-egui/Cargo.toml`, `xtask/src/layers.rs`, `crates/ui-egui/src/{lib,control,file_load,save_job}.rs`, new `cloud.rs`/`cloud/tests.rs`, `file_load_ui_tests.rs`. Must NOT change: local save/open success/failure/dirty semantics, `DocumentWatch` payloads/order/subscription, `BackgroundSavedEvent` JSON mapping, engine/doc/io/file formats, UI/toggles/login/network, wasm builds. Observer dispatch only enqueues to a worker (`cloud.rs:150-159`) and catches observer failures (`cloud.rs:82-91`).

QUESTION FOR ARCHITECT
none

## LESSONS PROPOSED
- At pre-fix `crates/ui-egui/src/lib.rs:328`, only `file_load_ui_tests` is declared; new `cloud/*` test modules are not compiled when copied. Appending the importer regression to the existing declared module makes fail-before hit `error[E0433]: cannot find \`cloud\` in the crate root` (MEASURED with rustc 1.99.1), matching `.forge/runner.config.json` loadErrorPatterns.
- [runner] Rust 1.99.1 emits `error[E0433]: cannot find \`cloud\` in the crate root` (not “could not find”); fail-before loadErrorPatterns must match the exact wording.

## Gate 1 decision (Architect)

APPROVE — All eight checks cover the identified test scope. Preserve the original item scope.

Reuse the corrected 16-file diff without merging the escalation branch. Retain the missing-link fixture correction.

Require pre-fix evidence of E0433 for the missing cloud module in the copied importer test, exactly one passing primary regression after implementation, both save regressions independently, and all 17 new tests passing. Treat any zero-test filter as a blocker.

Report actual filtered counts and verify wasm inclusion. Keep two Cargo jobs throughout.

## Correction required (audit/gate2 REJECT)

Latest audit verdict:
Q1 — Does it fix the item completely?
Claim: Implementation is complete and all post-fix checks pass, but the required pre-fix regression evidence FAILS its Gate 1 criterion.
- Product root cause fixed: boundary crate `crates/cloud` (Layer 0, `crates/cloud/src/lib.rs:117-155` trait; signed-out `onedrive.rs:15-57`; fake `fake.rs`), unconditionally installed on every `SolveApp` (`crates/ui-egui/src/lib.rs:1829`, `cloud.rs:70-96`), observer dispatch independent of `DocumentWatch` (`crates/ui-egui/src/control.rs:174-190` runs `cloud::saved` before `watch.subscribed()`; `control.rs:2628-2658` covers `post_background_saved`). Completion paths wired: off-screen/closed-tab `save_job.rs:374`, async Save All `save_job.rs:747`, sync Save All `save_job.rs:1017`, programmatic save `lib.rs:2490`→`control.rs:149`, opens `file_load.rs:2831,3200`, programmatic open `lib.rs:3161`. Dispatch is queue-only (`cloud.rs:142-158` worker thread); failures/panics are swallowed (`cloud.rs:77-90`), local results unchanged.
- Fail-before mode FAIL: `04-failbefore.result.md` before run exits 101 with `failed to load manifest for workspace member ...\crates\cloud ... failed to read ...\crates\cloud\Cargo.toml` — not `error[E0433]: cannot find \`cloud\` in the crate root`. Cause: fail-before copies `crates/cloud/src/tests.rs`, creating directory `crates/cloud/`, which matches workspace `members = ["crates/*"]` (`Cargo.toml:3`) with no manifest. Zero tests were compiled/run pre-fix. This violates Gate 1 (“Require pre-fix evidence of E0433 for the missing cloud module in the copied importer test”) and the recovery record (“Verify the before evidence names the missing cloud module in the copied test, not unrelated errors”). The test itself would target the defect (pre-fix `lib.rs:328` declares `mod file_load_ui_tests`; copied test references `crate::cloud` absent pre-fix), but the recorded proof is vacuous. NEW-TESTS-CMD before run has the same manifest error.

Commands + results (ran myself, `-j 2 --locked --profile ci`; no `.forge` edits):
- Primary exact `file_load_ui_tests::file_import_landing_notifies_cloud_observer_once`: 1 passed, 0 failed, 11416 filtered.
- Both save regressions by exact name: `unsubscribed_save_reaches_cloud_observer_once` 1 passed; `unsubscribed_background_control_save_notifies_cloud_observer_once` 1 passed.
- `p solidcraft-ui-egui --lib -- save_job:: file_load:: control:: cloud:: control_job:: file_load_ui_tests::`: 324 passed, 5 ignored, 11088 filtered.
- `p solidcraft-cloud --lib`: 3 passed. NEW-TESTS-CMD: 3 + 14 = 17 passed, 0 failed.
- Engine filter: 418 passed, 7 ignored. Doc spline: 1 passed. `cargo check -p solidcraft --all-targets`: exit 0 (1 existing dead-code warning).
- `cargo xtask layers`: exit 0 (73 crates); `cargo xtask skills`: exit 0. Wasm guard includes cloud via `xtask/src/layers.rs:46` + `xtask/src/main.rs:802-817`; direct `cargo check -p solidcraft-cloud --target wasm32-unknown-unknown` exit 0. `clang` is absent on this host, so full `cargo xtask wasm` fails at pre-existing `rquickjs-sys` (builder documented exit 1).

Test-quality note: Tests are level B via `Harness` with a real observer fake (`Recorder` fails/records) and rejecting `FakeProvider`; cover active, background control, off-screen, closed-tab, async/sync Save All, programmatic, importer landing, linked/missing-link/failed open, dirty-state preservation, observer failure. Missing-link fixture uses `linked_bodies: false`. No tautological asserts found. NEW-TESTS-CMD covers all 17 new tests across the copied files.

Q2 — Findings
- **Blocker**: fail-before evidence is a workspace manifest load failure (zero tests run), not the mandated E0433 in the copied importer test. `crates/cloud/src/tests.rs` being copied creates an incomplete workspace member under the `crates/*` glob. Rerun fail-before with the new crate's tests inline in `lib.rs` (or a copy policy that skips nonexistent crate dirs) to produce the required E0433 evidence.
- **Minor**: `FakeProvider::add_project` (`crates/cloud/src/fake.rs:45`) ignores `signed_out` despite its doc comment; test-only.
- **Minor**: `cargo xtask wasm` cannot pass on this host (no `clang`; pre-existing `rquickjs-sys` build requirement), not caused by this diff.

## LESSONS PROPOSED
- [runner] Fail-before copied `crates/cloud/src/tests.rs` into a tree lacking `crates/cloud/Cargo.toml`; `members = ["crates/*"]` then failed workspace manifest loading (exit 101, zero tests) and the runner still recorded “fail-before ok”. Skip copied test paths whose parent crate has no manifest, or reject manifest-load failures as fail-before proof.
- [project] A new crate's tests in a separate `src/tests.rs` create that crate directory during fail-before copying; inline new-crate tests in `lib.rs` so pre-fix evidence reaches the actual `error[E0433]` compile error.

VERDICT: REJECT: blocker — pre-fix fail-before evidence is a workspace manifest error from copied `crates/cloud/src/tests.rs` (zero tests run), not the required E0433 for the missing cloud module.

Reason: audit REJECT: blocker — pre-fix fail-before evidence is a workspace manifest error from copied `crates/cloud/src/tests.rs` (zero tests run), not the required E0433 for the missing cloud module.