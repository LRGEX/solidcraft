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

ITEM: M0-04-r-r — Verify and finish the cloud interface, signed-out OneDrive adapter and save and open observers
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

RE-RUN (created by `run.ts rerun`): re-run of M0-04-r, escalated — builder did not finish after 3 continues (last attempt: stall — session log 2026-12-18T12-57-47-151Z_01a2893a-e18f-7015-87e7-9534b4e8db95.jsonl…)
Base branch: dev. Gate 2 decisions: (none recorded)
Auditor results: (none recorded)
Gate 1 decision (newest): .forge/items/M0-04-r/02-gate1.decision.md
The builder may reuse the record code; the auditors judge it fresh.

Recovery from M0-04-r: Gate 1 approved all eight checks. Read .forge/items/M0-04-r/02-gate1.decision.md and inspect git show 9623254521. The record holds the unfinished builder changes, not a tested solution. Builder only: reuse that patch on the item branch after review, without merging the escalation branch. Check for missing edits, run all checks and fix any defects. Recheck both named regressions, including dirty state on the background session. Use the real pre-change base for NEW-CODE. Auditors review the entire change afresh.

The last Rust test compile produced artifacts until four seconds before the 900 s idle cutoff. Keep two jobs. Reuse target/ci. For slow builds use a background process with captured output and exit code outside the repository. Check real progress every 60–120 seconds with short tool calls. Do not leave builds running after role exit. Check disk space before compiling. Preserve caches. Record actual test counts and failures. Commit each verified step as it completes.

## Lessons (binding — .forge/lessons.md)

# solidcraft lessons (curated by the Architect only · read by every role · ≤40 lines · retired → lessons-archive.md)
- L1 Qualify mutable Git references with the snapshot date or pre-item SHA. Projects stays visible signed out. Authentication gates cloud operations only.
- L2 M0-02 05-auditor and 06-builder — Use isolated app state, quote PowerShell paths and measure cache bytes after exit. Allow more than an hour for Windows thin LTO.
- L3 M0-02-r Gate 2 and docs/cloud/windows-baseline.md — Separate cold and warm release timings. Preserve the target. Capture exit codes immediately and verify sample counts from raw records.
- L4 M0-03 control.rs:156 and save_job.rs:374,753,1008 — DocumentWatch skips unsubscribed clients. Verify closed-tab, asynchronous and synchronous saves separately. Pin source citations to a commit.
- L5 M0-02b warm-monitor.csv and verification script — A release relink took 113 min 48 s. Use focused CI-profile checks for development. Wait for the expected document before inspecting a launch.
- L6 M0-04 Gate 1 and control.rs:2607 — Background control saves bypass post_design_saved_for. Cover control_job and file_load_ui_tests explicitly. Layer 0 additions require the wasm guard.
- L7 M0-04-r state.json and control_job.rs — Monitor long Cargo builds with short log checks. A failed background save must preserve dirty state even when it posts no event.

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
M0-04-r-r — Verify and finish the cloud interface, signed-out OneDrive adapter and save/open observers · Tier 2 · code · NEW-CODE true

SYMPTOM
MEASURED at HEAD `ca3490add3` (dev / forge/M0-04-r-r): deliverable absent — `ls crates/cloud` → “No such file or directory” (exit 2); `git merge-base --is-ancestor 9623254521 HEAD` → no. The recorded work exists only on `escalated/M0-04-r` at `9623254521` (16 files, +1154/−14; code tree of its parent `262e1722d5` equals HEAD except `.forge`). Unverified: `target/ci/deps/` has `solidcraft_cloud-e26844578e47bce1.exe` (16:17) but no `solidcraft_ui_egui-*.exe` test binary; ledger records 3 cloud unit tests passed and the UI build interrupted. Static review found one new test that will fail by assertion (below). Tests not executed here (RL8).

ROOT CAUSE
1. Missing deliverable on item branch: the patch was only preserved on `escalated/M0-04-r`; HEAD is the pre-change base (`git diff --stat 9623254521 HEAD -- ':!.forge'` shows the whole cloud patch removed). Builder must apply the record diff, not merge that branch.
2. Recorded test defect (MEASURED by source trace): in `crates/ui-egui/src/cloud/tests.rs`, `linked_assembly` saves the assembly with `a.execute("file.save", &json!({}))`. Default `Session.linked_bodies = true` (`crates/engine/src/lib.rs:2769`; `crates/engine/src/cmd/file.rs:3381-3382`), so the link’s bodies stay embedded (`file.rs:4217-4219`) and `left_out` is false (`component_link.rs:258-264`). At open, `OpenChecks.link_warning` is only `component_link_open_warning` (`file.rs:2634-2636`), which reports cycles/incomplete walks only (`design_link.rs:682-695`), and `read_left_out_bodies` returns empty when no link is left out (`component_link.rs:950-953`); `opened_warnings` (`file.rs:3080`) is built only from those fields. Deleting `part` therefore yields `warnings: None`, `link_warning: None`; `missing_link_open_notifies_cloud_observer_with_warning` fails `assert!(event.link_warning.is_some() || !event.warnings.is_empty(), ...)`. Existing engine proof: saved-with-bodies assembly keeps payloads (`component_relink_tests.rs:2774-2781`); missing link warns only when saved `linked_bodies: false` (`component_relink_tests.rs:3016-3028`: `errors: 1`, warning “has no bodies”).
Other patch pieces match the approved hook map (save hooks in `control.rs:151-171,2607-2650`; open hooks `file_load.rs:2828,3184`, `lib.rs:3156`; `("cloud", Layer(0))` includes the crate in `wasm_check`, `xtask/src/main.rs:802-817`); no other defect found statically.

INVESTIGATOR AGREEMENT
single investigator

PLAN + TEST RADIUS
- Apply `git diff 9623254521^ 9623254521` onto the item branch (no merge). Keep the recorded implementation otherwise unchanged.
- Fix the missing-link fixture: give `linked_assembly` a `linked_bodies: bool` parameter (or a second helper) and, for `missing_link_open_notifies_cloud_observer_with_warning`, save the assembly with `"linked_bodies": false` while the part exists, then delete the part and open. Expect `doc.open` `errors: 1`, warnings containing “has no bodies” (`component_relink_tests.rs:3016-3027`), one `OpenedDesign` with non-empty warning/link data, session clean. Keep default saved-with-bodies fixture for `linked_open_notifies_cloud_observer_once` (expects empty warnings).
- Build/test with `-j 2`, reuse `target/ci`, background logs outside the repo; run all eight TEST-CMDs. Expected filtered counts (static, Windows-active): `cloud::` 11 (new), `save_job::` 35 (33+2), `file_load::` 57, `control::` 122, `control_job::` 25, `file_load_ui_tests::` 79 (78+1) = 329 (315 existing + 14 new); confirm by actual run/list output.
- REGRESSION (both level B, component with fakes; pre-fix fails by compile/load accepted in M0-04-r 02-gate1):
  `unsubscribed_save_reaches_cloud_observer_once` — `crates/ui-egui/src/cloud/tests.rs`
  `unsubscribed_background_control_save_notifies_cloud_observer_once` — same file
  Run each: `cargo test --locked --profile ci -j 2 -p solidcraft-ui-egui --lib -- cloud::tests::<name> --exact`
- Keep green: all eight item TEST-CMD lines (`solidcraft-cloud --lib`; UI filter `save_job:: file_load:: control:: cloud:: control_job:: file_load_ui_tests::`; engine linked filter; `cargo check -p solidcraft --all-targets`; doc spline test; `cargo xtask layers`; `cargo xtask skills`; `cargo xtask wasm`).

ALTERNATIVES CONSIDERED
- Keep the saved-with-bodies assembly and drop the warning assertion: rejected — item requires missing-link coverage, and asserting only an open event would not prove warning propagation.
- Make engine `doc.open` warn about missing linked files even when bodies are embedded: rejected — changes engine/file semantics outside M0-04’s observer scope; M0-04 must forward the existing reply.

RISK / BLAST RADIUS
Patch touches new `crates/cloud` (5 files), root `Cargo.toml`/`Cargo.lock`, `crates/ui-egui/Cargo.toml`, `xtask/src/layers.rs` TABLE, `lib.rs`, `control.rs`, `file_load.rs`, `save_job.rs`, new `cloud.rs`/`cloud/tests.rs`, `file_load_ui_tests.rs`. Must NOT change: local save/open success/failure/dirty semantics, `design.saved`/`design.opened` payloads or ordering (moved `previous_path` computation yields the same value), `DocumentWatch` subscription behavior, engine/doc/io code, file formats/link resolution, worker threading, any UI/toggle/title-bar/login/network. `BackgroundSavedEvent.disk` becomes `Option<FileStamp>` (`control.rs:2592,2995`), mapped back to identical JSON (`control.rs:2650`). Observer dispatch only enqueues to a once-per-process `cloud-observer` thread; no I/O on the window thread.

QUESTION FOR ARCHITECT
none

## LESSONS PROPOSED
- `doc.open` produces missing/unreadable link warnings only for links saved without bodies (`linked_bodies: false`): `OpenChecks.link_warning` checks cycles only (`engine/src/cmd/design_link.rs:682-695`) and `read_left_out_bodies` returns empty when bodies are embedded (`component_link.rs:258-264,950-953`). Fixtures expecting a missing-link warning must save with `linked_bodies: false` before deleting the part (evidence: `component_relink_tests.rs:2774-2781,3016-3028`).
- Recovery record `9623254521` on `escalated/M0-04-r` holds the full 16-file cloud patch relative to `262e1722d5`; apply its diff on the item branch, and note `target/ci/deps` already has a built `solidcraft_cloud` test exe but no ui-egui test exe.

## Gate 1 decision (Architect)

APPROVE — The eight checks cover the identified test scope. Preserve the original item scope.

Apply the recovered patch without merging the escalation branch. Correct the missing-link fixture using `linked_bodies: false` and retain the warning assertions.

Verify both named regressions, background-session dirty state, actual filtered test counts and wasm inclusion. Keep two Cargo jobs for all checks. Treat the recovered implementation as unverified until the checks pass.

## Continue

A previous builder attempt timed out or stalled. Its commits are already on the branch — read them, verify they work, and continue from there; do not redo them:

e13b40d90d fix(cloud): save linked assembly without bodies in missing-link fixture
dada6adcfd fix(cloud): add permanent cloud boundary and save/open observers

Its uncommitted leftovers were set aside by the runner; do not look for or use any git stash.