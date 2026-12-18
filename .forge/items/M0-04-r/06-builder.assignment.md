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

ITEM: M0-04-r — Add the permanent cloud interface and signed-out OneDrive adapter with save and open coverage
Architect: no PRE-FIX — escalation class "gate1 rejected twice" does not prove the code wrong; add PRE-FIX: escalated/M0-04 by hand if the record code is the true pre-fix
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

RE-RUN (created by `run.ts rerun`): re-run of M0-04, escalated — gate1 rejected twice (last: The item’s TEST-CMD omits `control_job::`, `file_load_ui_tests::` and `cargo xtask wasm`. Add all three before building.) [decision 04]
Base branch: dev. Gate 2 decisions: (none recorded)
Auditor results: (none recorded)
Gate 1 decision (newest): .forge/items/M0-04/04-gate1.decision.md
The builder may reuse the record code; the auditors judge it fresh.

Carry forward both Gate 1 decisions from M0-04 and the test plan in 03-investigator.result.md. Include both regression tests in crates/ui-egui/src/cloud/tests.rs under cloud::tests:
- unsubscribed_save_reaches_cloud_observer_once
- unsubscribed_background_control_save_notifies_cloud_observer_once

Exercise the separate post_background_saved path through a queued background control save with DocumentWatch unsubscribed. Check exactly one event per success, none on failure, and unchanged dirty state on failure. Cover the file import landing path and verify actual filtered test counts for every affected group. Verify the new crate is included in the wasm guard. Keep existing checks. Use two Cargo jobs for guards as well as focused builds to bound memory.

## Lessons (binding — .forge/lessons.md)

# solidcraft lessons (curated by the Architect only · read by every role · ≤40 lines · retired → lessons-archive.md)
- L1 Qualify mutable Git references with the snapshot date or pre-item SHA. Projects stays visible signed out. Authentication gates cloud operations only.
- L2 M0-02 05-auditor and 06-builder — Use isolated app state, quote PowerShell paths and measure cache bytes after exit. Allow more than an hour for Windows thin LTO.
- L3 M0-02-r Gate 2 and docs/cloud/windows-baseline.md — Separate cold and warm release timings. Preserve the target. Capture exit codes immediately and verify sample counts from raw records.
- L4 M0-03 control.rs:156 and save_job.rs:374,753,1008 — DocumentWatch skips unsubscribed clients. Verify closed-tab, asynchronous and synchronous saves separately. Pin source citations to a commit.
- L5 M0-02b warm-monitor.csv and verification script — A release relink took 113 min 48 s. Use focused CI-profile checks for development. Wait for the expected document before inspecting a launch.
- L6 M0-04 Gate 1 and control.rs:2607 — Background control saves bypass post_design_saved_for. Cover control_job and file_load_ui_tests explicitly. Layer 0 additions require the wasm guard.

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
M0-04-r — Add permanent cloud interface and signed-out OneDrive adapter with save/open coverage · Tier 2 · code · NEW-CODE

SYMPTOM
Deliverable absent. MEASURED at HEAD `262e1722d5c1ed9196f7501806a6ca098a6c24dd` (read-only inspection): `ls crates` has no `cloud`; `grep -rn solidcraft-cloud Cargo.toml Cargo.lock crates/ xtask/` has no hit; no `ui-egui/src/cloud.rs` or `cloud/` directory. Retry branch `escalated/M0-04` is at `ce02c512a5` with no cloud code (`git ls-tree -r escalated/M0-04 --name-only | grep crates/cloud` empty), so there is no record code. Both Gate 1 fixes are already in `.forge/items/M0-04-r/item.md`: TEST-CMD now includes `control_job::`, `file_load_ui_tests::` and `cargo xtask wasm` (MEASURED). No tests executed (RL8); counts are a static `#[test]`/cfg scan.

ROOT CAUSE
MEASURED by source inspection:
- Save notification is subscriber-gated: `crates/ui-egui/src/control.rs:156-159` `let watch = app.design_watch; if !watch.subscribed() { return; }`; `control.rs:2607-2609` `post_background_saved` does `if watch.subscribed() && !events.is_empty() { ... }`. Unsubscribed local saves produce zero notifications.
- All save successes funnel through `post_design_saved_for`: active `save_job.rs:332,539`; off-screen tab/closed-tab `adopt_off_screen` `save_job.rs:367-374` (`post_design_saved_for` at `:374`) and adopted metadata `:739`; async Save All `:753` (inside `adopt_saved_metadata`), sync Save All `:1008`; programmatic `lib.rs:2484-2487`; control active saves via `save_job.rs:332`.
- Background control saves bypass that: `control.rs:2958-2962` pushes `BackgroundSavedEvent`; `control_job.rs:2285-2286` calls `post_background_saved`; entered from `control_job.rs:2528` `drain_background_chat_jobs` and `:2694` `run_background_control_request`. A queued request targeting a background tab (`document` param, `documents.rs:2484-2547`) runs through this path.
- Open landing: `Kind::Open` covers `doc.open` and `file.import` (`file_load.rs:256,1325,1411` plugin_import); successful landing calls `documents::design_opened` at `file_load.rs:3185` (shown/importer), `file_load.rs:2828` (behind), `lib.rs:3156` (programmatic). Failed opens never land; save failure branch `save_job.rs:557-559` never posts.
- Wasm guard: `xtask/src/main.rs:793-817` checks every metadata crate classified `Layer(_)`/`Shared` plus `solidcraft-web`/`ui-kit-gallery`; `xtask/src/layers.rs:235-237` classifies by `short_name` (strips `solidcraft-`) from `TABLE`; unregistered crates fail `xtask layers` (`layers.rs:352`). Adding `("cloud", Class::Layer(0))` to `TABLE` includes `solidcraft-cloud` in the wasm guard (MEASURED static logic).
- Actual filtered counts (static scan, Windows-active; unix-cfg tests excluded): `save_job::` 33 (37−4), `file_load::` 57 (62−5), `control::` 122, `control_job::` 25, `file_load_ui_tests::` 78 (80−2) = **315 existing UI tests**; `cloud::` 0 existing. Engine filter: `an_assembly_file_links_a_part_file` 1 + `design_link::` 12 (15−3 unix) + `component_link::` 99 (100−1 unix) = **112**; doc spline test 1.

INVESTIGATOR AGREEMENT
single investigator

PLAN + TEST RADIUS
- Add `crates/cloud` (`solidcraft-cloud`, Layer 0, std-only/wasm-safe, no workspace deps): provider-neutral opaque IDs, `Capabilities`, provider trait, test fake, and signed-out `onedrive` module implementing the trait (capability report only; no network/login/UI/toggle/provider). Register `("cloud", Class::Layer(0))` in `xtask/src/layers.rs` TABLE; add workspace dependency and unconditional `solidcraft-ui-egui` dependency; update `Cargo.lock`.
- Add `crates/ui-egui/src/cloud.rs` with an always-installed observer field on `SolveApp` (beside `design_watch`, `lib.rs:1477,1824`), observer trait with enqueue-only non-blocking dispatch, ignored observer errors, recorder fake, signed-out OneDrive boundary. Invoke before the watch checks in `control::post_design_saved_for` (`control.rs:156`) and per event in `post_background_saved` (`control.rs:2607-2618`): exactly one event for active/off-screen/closed-tab/async Save All/sync Save All/programmatic/background-control saves; zero on failure/cancel/refusal/disk-prompt, dirty state preserved.
- Open landing: call one `cloud` helper after `design_opened` at `file_load.rs:3185` (shown, including `file.import` importer opens), `file_load.rs:2828` (behind), `lib.rs:3156` (programmatic); payload includes `document_id`, `path`, `read_only`, warnings/link_warning from the reply (`engine/src/schema/file.rs:1703-1707`); no event for inserts/rewrites/failed opens. No preview/GLB (M0-05).
- Tests: existing `save_job.rs`, `file_load.rs`, `control.rs`, `control_job.rs` modules for save/open/failure/observer-bug paths with unsubscribed `DocumentWatch`; required regressions in `crates/ui-egui/src/cloud/tests.rs` under `cloud::tests`: `unsubscribed_save_reaches_cloud_observer_once` and `unsubscribed_background_control_save_notifies_cloud_observer_once` (queued background control save targeting a background tab's `document_id`, one event on success, zero + unchanged dirty on failure). Cover importer landing (`file.import`) and linked two-part open/missing link. Level B (component with fakes). Run each: `cargo test --locked --profile ci -j 2 -p solidcraft-ui-egui --lib -- cloud::tests::<name> --exact`.
- Keep all item TEST-CMD checks green: `solidcraft-cloud --lib`, UI filter (315 existing + new), engine filter (112 existing), `cargo check -p solidcraft --all-targets`, doc spline test, `cargo xtask layers`, `cargo xtask skills`, `cargo xtask wasm`. Keep existing `DocumentWatch` protocol/payloads and local save/open semantics untouched. NEW-CODE caveat: pre-fix fails by compile/load (crate/module absent), not assertion; there is no record code.

ALTERNATIVES CONSIDERED
- Publish through `DocumentWatch` or a new control event: rejected — subscriber-gated (`control.rs:156-159,2609`), misses signed-out local use and changes control protocol.
- Hook inside engine `Session::execute`/`file.save`/`doc.open`: rejected — no tab/host context, breaks layering, couples CLI/engine local saves to cloud and misses background control batching.

RISK / BLAST RADIUS
Touches new `crates/cloud`, root `Cargo.toml`/`Cargo.lock`, `crates/ui-egui/Cargo.toml`, `xtask/src/layers.rs` TABLE, `lib.rs`, `control.rs`, new `cloud.rs`/`cloud/tests.rs`, and existing test modules. Must NOT change: local save/open success/failure semantics, dirty state, `design.saved`/`design.opened` payloads/order, subscription behavior, file formats/links, worker threading, or add any UI/toggle/title-bar/login/network. Observer dispatch must stay non-blocking with no I/O on the window thread.

QUESTION FOR ARCHITECT
Confirm NEW-CODE fail-before is accepted for the two regressions (absent crate/module → compile/load failure, not assertion), since `escalated/M0-04` carries no record code.

## LESSONS PROPOSED
- `post_background_saved` (`control.rs:2607`) is called only when `saved_events` or recent paths exist (`control_job.rs:2285`), so a failed background control save posts nothing; tests must still pin dirty-state preservation on the background session.

## Gate 1 decision (Architect)

APPROVE — Corrected test scope covers both prior Gate 1 findings.

Accept NEW-CODE compile/load failure as pre-fix evidence for both named regressions. Verify actual filtered test counts during the build, include the new crate in the wasm guard, and enforce two Cargo jobs for all checks. Preserve the original item scope.

## Continue

A previous builder attempt timed out or stalled. Its commits are already on the branch — read them, verify they work, and continue from there; do not redo them:

(no commits yet)

Its uncommitted leftovers were set aside by the runner; do not look for or use any git stash.