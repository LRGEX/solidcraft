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

ITEM: M0-03 — Trace save, open, linked files, meshes and existing UI controls for cloud projects
TIER: 1
KIND: docs
USER-SPEC: .forge/cloud-spec.md (locked 2026-12-18)
GATE-EFFORT: medium
SYMPTOM: Integration points have not been verified.

Document source paths and symbols in docs/cloud/integration.md. Follow a successful save and failed save, linked assembly open, command calls, component tessellation, thumbnail and UI paths. Map existing controls and worker patterns. Propose minimal hooks and tests. Review with the Architect before M0-04.

Read .forge/cloud-spec.md and AGENTS.md. Work on the fork only. No upstream writes, issues, PRs, pushes or Forge edits by roles. Leave Git publication to the runner.

## Lessons (binding — .forge/lessons.md)

# solidcraft lessons (curated by the Architect only · read by every role · ≤40 lines · retired → lessons-archive.md)
- L1 Qualify mutable Git references with the snapshot date or pre-item SHA. Projects stays visible signed out. Authentication gates cloud operations only.
- L2 M0-02 05-auditor and 06-builder — Use isolated app state, quote PowerShell paths and measure cache bytes after exit. Allow more than an hour for Windows thin LTO.
- L3 M0-02-r Gate 2 and docs/cloud/windows-baseline.md — Separate cold and warm release timings. Preserve the target. Capture exit codes immediately and verify sample counts from raw records.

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
M0-03 · Tier 1 · KIND docs. Deliverable is `docs/cloud/integration.md` on fork `dev` only.

SYMPTOM
Integration points unverified: the map document does not exist (MEASURED):
- `test -e docs/cloud/integration.md` → exit 1; `ls docs/cloud` shows only `fork-baseline.md` and `windows-baseline.md`.
- `rg -n -i "cloudintegration|cloud_integration|cloud hook|design\.save_failed|design\.open_failed" crates apps` → 0 hits.
- `git status --porcelain` is clean except the runner's untracked `.forge/...` files.

ROOT CAUSE
Docs-only gap, no code defect (MEASURED by the commands above): `docs/cloud/integration.md` was never written, so M0-04 has no reviewed boundary map. Every path below exists and is verified by read/grep at the cited lines; no cloud hook or integration type exists yet.

INVESTIGATOR AGREEMENT
single investigator

PLAN + TEST RADIUS
1. **Save success + failure (write in doc):** UI `toolbar.rs:1080 save()` → `save_job::start("file.save")` 1104 (Ctrl+S 3800; native menu `apps/solidcraft/src/native_menu.rs:116`); worker `save_job.rs:154` (`preview:true`, `Session::scratch()`), thread `"save"` 204, `tick` 517, `adopt_save` 538, `control::post_design_saved` 539, `also_export::after_save` 547; programmatic `SolveApp::run` (`ui-egui/src/lib.rs:2342`, save post 2484-2487, status 3159+). Engine: `file.save` (`engine/src/cmd/file.rs:157`) → `save()` 4608 → `write()` 3318 prechecks (fs, active Form, name, plugin data, `moved_uncaptured`, `read_only`, `disk_changed`; link-cycle warning only) → `write_file` 3408 → `write_bytes` 3599 → `container_bytes` 4339 (thumbnail `thumbnail::png` 4357, preview 4355) → `safe_write::write_design_atomic` (`io/src/safe_write.rs:595`, `.bak`) → `mark_saved` 3717; `write_design_container_with_thumbnail` (`io/src/design.rs:352`, PNG 669). Failed save leaves the live session untouched until adoption; `FileChangedOnDisk` opens `app.disk_prompt` (`save_job.rs:555`); tests `save_job.rs:1084,1118`; `design.saved` is success-only (`control.rs:144-171`, early return 156 when no subscriber), background saved 2607/2959, with no save-failed event.
2. **Linked assembly open (write in doc):** `pick_open_file` 5367 → `open_chosen_file` 5386 → `open_path_async` 5330 → `file_load::begin` 895 / `begin_request` 981; worker `start` 1512, thread `"file-load"` 1697, partial `"file-load-picture"` 1665, `compute` 2181, `tick` 2353 → `land_now` 2894 → `documents::adopt` 2854 / `open_tab` 2767; `documents::design_opened` 1750 (from `file_load.rs:3185`), `open_meshing::start` 3104; preview `file_load.rs:1711` → `saved_picture` 2095 → `thumbnail::render_meshes` 2134. Engine: `doc.open` (`file.rs:70`) → `open()` 2437; `read_design` 2960 → `io::read_design_file_to_open` (`io/src/design.rs:1746`); `resolve_design_links` (`component_link.rs:251` → `design_link::located`), `read_left_out_bodies` (`component_link.rs:913`; `file.rs:2640`) → `design_link::read_linked_file` 797 (`vfs::read_design_path`/limits; `LinkState` 704, `LinkProblem` 733), `opened_design` 2996 (`OpenedDesign` schema `file.rs:1679`); linked commands `component.insert_design` (`component_link.rs:88`→4572), `update_links` 117→5509, `links` 209, `relink` 132→7132; relative paths `stored/resolve/located/filed` in `design_link.rs`.
3. **Commands, tessellation, thumbnail (write in doc):** choke points `SolveApp::run` 2342 / `after_command` 2516; control `execute` (`control.rs:278`), `handle` 981, `ui_file` 1750, `save_job::start_control` 235, `DocumentWatch`; engine `Session::execute` (`engine/src/lib.rs:5615`) → registry `cmd/mod.rs:830,860,1060`, `engine-app/src/lib.rs:14`; desktop control server `apps/solidcraft/src/control_server.rs:158`; host `Services` (`ui-egui/src/lib.rs:745`; desktop `persist_design: None`, `apps/solidcraft/src/lib.rs:1421`). Tessellation: `ModelBody::mesh`/`mesh_in_place`/`cached_mesh` (`doc/src/eval.rs:795,1069,1234`), warm worker `open_meshing.rs:177,96,99`; export `export_to_stamped` (`file.rs:4934`), `export_glb` (`io/src/glb.rs:320,346`), `mesh_data` 4572, `saved_preview` 4498 (warm meshes only). Thumbnail: `thumbnail.rs` `render` 57/`render_meshes` 66/`png` 78/`exported` 141; renderer `capture.rs` install/`png_transparent` 314; desktop install `ui-egui/src/gpu.rs:189,252`; saved PNG readers `io/src/design.rs` `read_design_thumbnail*` and `design-preview` (`lib.rs:49`, `model.rs:53`); Home `home.rs:178,365`.
4. **UI controls + workers (write in doc):** existing controls: Start page `home.rs:820 show`, rail 938, `start_body` 992, recent 1070, `ui-kit/src/start_page.rs:21,150`; File menu `toolbar.rs:765`, tabs `workspace.rs:36,51`, documents `documents.rs:2767`; browser `browser.rs:392` + `ui-kit/src/browser.rs:506,878`; kit components (`panel`, `card`, `grid`, `search`, `file_preview`, `part_card`, `menu`, `confirm`, `status`), `Container`/`Surface` (`ui-kit/src/container.rs:539,640`), tokens `theme/src/lib.rs:1051`, `solidcraft_ui_text::tr!`/`assets/locales`. `browser.rs:473 cloud_panel` is point-clouds, not cloud projects. Worker pattern: plain `std::thread` + `mpsc`, named in `ui-egui/src/worker.rs` (`spawn`/`spawn_or_run`), `Progress` cancellation + `operations.rs` rows, polled in `SolveApp::logic` 5937 (ticks 5971-6000): `save_job.rs`, `file_load.rs`, `open_meshing.rs`, `also_export.rs:73,88`, `control_job.rs`, `home.rs` thumbnail thread, `render_jobs.rs`.
5. **Hooks + tests to propose in the doc (implement M0-04/M0-05):** one always-on app-level observer beside `control::post_design_saved_for` (before the subscriber early-return) and `post_background_saved`, plus open landing (`land_now`/`design_opened`), receiving document_id/path/previous_path/disk or path/read_only/links/warnings; optional save-failed hook at `save_job` error branches; preview/GLB job on `Session::scratch()` worker (`also_export` pattern) calling `io::export_glb` + `thumbnail::render/png` without mutating the live session; UI mounted in existing shell/kit controls, visible signed out, sign-in gates operations only. Proposed future tests (Kind B via `Harness`/fakes): `crates/ui-egui/src/save_job.rs` hook fires once on Ok and zero on Err; `crates/ui-egui/src/file_load.rs` linked-assembly open reports links/warnings; `crates/engine/src/thumbnail.rs` or `crates/io/src/glb_tests.rs` two-part assembly produces GLB+PNG from a scratch copy with source revision/dirty/files unchanged; keep green when implemented: `save_job.rs:1084,1118,1522`, `control.rs:5289,5294,5324`, `file.rs:11716`, `design_link.rs:1015+`, `component_link.rs` update/read-left-out tests, `glb_tests.rs`, `thumbnail.rs`.
REGESSION: **NO test file — KIND docs.** Only `docs/cloud/integration.md`; verification from repo root: `git diff --name-status -M` must show `A\tdocs/cloud/integration.md` (`git status --porcelain --untracked-files=all` before staging). No existing suite runs for this docs-only diff.

ALTERNATIVES CONSIDERED
- Implement hooks in M0-03: rejected — Tier 1 docs item; spec assigns permanent boundaries to M0-04 and requires this Architect review first.
- Reuse `DocumentWatch` events (`design.saved`/`design.opened`) as the hook: rejected — subscriber-gated (`control.rs:156`) and success-only (`control.rs:151-171,2607`), so it misses failed saves, link warnings and signed-out/idle use.
- Hook inside `Session::execute`: rejected — engine has no tab/host context, and ordinary/CLI local saves must stay independent of cloud services.

RISK / BLAST RADIUS
Docs-only diff; no code, geometry, formats, saves, settings or UI change now. Must NOT change: ordinary local save/open semantics, `.sc`/JSON format, link resolution/relative paths, thumbnail/GLB output, worker threading, or add a new workspace/title-bar/toggle; Projects stays visible signed out. Proposed M0-04 hook blast radius: five save-adoption sites (`save_job.rs:332,374,539,739,1008`), open landing (`file_load.rs:2894-3185`), and `post_background_saved`; one observer prevents per-caller drift.

QUESTION FOR ARCHITECT
Should M0-04 hang cloud sync on an always-on app-level observer at the save-adoption/open-landing points (proposed), rather than on the subscriber-gated `DocumentWatch` control events?

## LESSONS PROPOSED
- `DocumentWatch` events are subscriber-gated and success-only: `post_design_saved_for` returns before posting when no control client is subscribed (`crates/ui-egui/src/control.rs:156-158`), and there is no save-failed/open-failed event; cloud sync must use an always-on app-level hook, not event listeners.

## Gate 1 decision (Architect)

APPROVE — Documentation-only scope and verification are sufficient.

Use the always-on desktop observer at successful save adoption and open landing. `DocumentWatch` is subscriber-gated.

Document active, background and programmatic saves. Propose tests for exactly-once notification without subscribers and zero notifications on failure.

Keep local saves independent of cloud services. Reserve implementation for M0-04 and preview generation for M0-05.