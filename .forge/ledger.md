# SolidCraft cloud projects

## Current position
- 2026-12-24 — USER PAUSE. Four of nine steps accepted. M0-04-r-r-r parked as escalated after power failure. The owner confirmed all processes stopped. Stale lock released. Code remains on forge/M0-04-r-r-r at 266105f772. Item history is on dev.

## Standing rules
- Run heavy cargo commands on Ezme through E:/SolidCraft-builds/smart-cargo.cmd (same arguments as cargo, runs in the current folder, returns cargo's exit code, 75 = critical stop). It adapts the load to CPU temperature and games. Use it in role commands and new TEST-CMD lines, without `-j 2`. The release script uses it.
- Use E:/SolidCraft-builds/Build-SolidCraft.ps1 for new isolated Windows release builds. Preserve shared caches and successful targets. Keep failure logs outside disposable targets.
- runner synced to d3855c2 on 2026-12-18. F301 nudge confirmed. Allow six hours locally for M0-04-r-r-r including its isolated compile. Review after acceptance. Use the CI profile for focused checks.
- Follow .forge/cloud-spec.md, CLAUDE.md and AGENTS.md. Work only in LRGEX/solidcraft. Upstream is read-only. Fetch and rehearse merges locally. Never open upstream issues or PRs, comment or push.
- Forge works on dev. Keep main stable. No changes to Forge itself. Give the user a specification for the Forge Architect if needed.
- Use Claude Opus 5.6 medium at both gates, including tier 2 (owner, 2026-12-24). The runner passes no model name, so the gate uses the Claude Code default model. Check that it is Opus 5.6 before a run. Use Pi with OpenCode Go DeepSeek V4.1 Flash for all roles.
- Use backticked IDs in Next action and descriptive ITEM lines for Control Room. Review test scope before each implementation.

## Design intake
- I1 — “you don't run any items until I lock the spec with you” — lock received on 2026-12-18.
- I2 — “starting with OneDrive” — isolate adapters for future providers.
- I3 — “we use the same what is already there” and “always there” — permanent native integration.
- I4 — “our fork only” — restrict maintenance to the fork.

## Decisions
- 2026-12-18 — User locked .forge/cloud-spec.md and authorized Batch 1. Product changes require explicit approval.

- 2026-12-24 — Owner: sync upstream, no more work on the old version. dev is on release 0.71.0 (merged 1a545b4f83, same content as tag v0.71.0). main is unchanged. This came before the M0-07 rehearsal, which stays planned.
- 2026-12-24 — Owner approved the smart build command. Builds keep running during games. At 95 C the load goes down and the build continues. Only a critical state stops it. The Forge pause stays.
- 2026-12-21 — Owner approved parking after power loss. No builds or retries until the explicit release in Next action.

## Roadmap
### M0
| Step | Type | Items | Depends | Status | Note |
|---|---|---|---|---|---|
| 1 | item | M0-01 |  | | Pin the Windows fork baseline and document where cloud integration belongs |
| 2 | item | M0-02>M0-02-r | 1 | | Build and launch the untouched Windows app and measure the cold build |
| 3 | item | M0-03 | 2 | | Trace save, open, linked files, meshes and existing UI controls for cloud projects |
| 3b | item | M0-02b | 2 | | Measure the warm rebuild in a separate builder session |
| 4 | item | M0-04>M0-04-r>M0-04-r-r>M0-04-r-r-r | 3, 3b | | Add permanent desktop cloud integration boundaries and isolate OneDrive behind a Rust interface |
| 5 | item | M0-05 | 4 | | Generate a thumbnail and interactive GLB preview from a two-part assembly without changing it |
| 6 | item | M0-06 | 5 | | Register fork changes and test local saves, reopening and preview integrity |
| 7 | item | M0-07 | 6 | | Rehearse a clean upstream merge, a deliberate conflict and recovery in a disposable clone |
| 8 | item | M0-08 | 7 | | Check upstream weekly or on request and produce a tested Windows installer only for changed code |

## New PC handoff
- Read the locked .forge/cloud-spec.md, docs/cloud/fork-baseline.md, docs/cloud/integration.md and docs/cloud/windows-baseline.md. The old PC took 3 h 35 min 42 s cold and 1 h 53 min 48 s warm. Reassess jobs, storage and timeouts on the new hardware.
- The 2026-12-21 pause record is on dev at 5cf3c3517d. The parked branch contains 1915a38a31 and the correction 266105f772. Neither commit has final approval.
- Read .forge/items/M0-04-r-r-r/state.json, 04-failbefore.result.md, 05-auditor.result.md and 06-builder.result.md in that item folder. The original pre-fix run failed on a missing Cargo manifest. The auditor rejected that evidence. The correction inlined the new crate tests. Verify the actual missing cloud module before the fix and exactly one passing importer test afterwards.
- The correction builder reported 3 cloud, 324 UI, 418 engine and 1 document tests passing. The full wasm check failed because clang was missing. The cloud-only wasm check passed. Full CI remains unverified. Do not count the recorded correction as an accepted item.
- The release wrapper and .forge/runner.local.json are machine-local. Verify their availability before use. The old machine used two Cargo jobs, a six-hour builder allowance, two-hour test limit and one-hour idle limit. Recheck the Codex nudge on the new machine. See Forge inbox issues #322, #323 and #329 for prior observations.

## Backlog
- M1 personal OneDrive sync, then M2 project browser and revision history. See the locked spec.

## Next action
0. The build hold ended on 2026-12-24 (owner: run the build). The Forge pause stays: start no item until the owner says so.
1. USER PAUSE — Do not resume any Forge item until the user confirms the new computer is ready and authorizes resumption.
2. `M0-04-r-r-r` — Rerun on 0.71.0: reuse the diff of 266105f772. Known conflict: crates/ui-egui/src/file_load_ui_tests.rs, keep both sides. Upstream changed the save and open paths (agent saves on the save worker, background tabs), so check again that each save notifies once. Make FakeProvider::add_project respect signed_out. Use smart-cargo in TEST-CMD after a runner call test. clang is installed. Only after release, fetch origin/dev and origin/forge/M0-04-r-r-r. Verify 266105f772 and the recovered built range before planning recovery. Tune the new PC and check clang for wasm. Correction verification, audit and Gate 2 remain outstanding. Never merge the parked branch as accepted.
3. `M0-05` — Generate a thumbnail and interactive GLB preview from a two-part assembly without changing it.
4. `M0-06` — Register fork changes and test local saves, reopening and preview integrity.
5. `M0-07` — Rehearse a clean upstream merge, a deliberate conflict and recovery in a disposable clone.
6. `M0-08` — Check upstream weekly or on request and produce a tested Windows installer only for changed code.

## Metrics
- 2026-12-24 — Sync to 0.71.0 on the new PC (Ryzen 9 9950X3D2, 64 GB). Release build 39.8 min, highest CPU 93.5 C, lowest free RAM 10 GB. Focused tests: UI 336, engine 478, document 1 passed. The first UI run had 1 failure: save_job an_agents_save_is_written_on_the_save_worker compares file sizes that can differ between two saves (upstream test, flaky). It then passed 10 of 10 runs. App save and reopen passed. xtask layers and skills passed. Not run: full suite, wasm, clippy.
- 2026-12-18 — M0-01 · accepted after one correction · CI later failed in Clippy · three Codex calls, 89.7 s, cost unreported.
- 2026-12-18 — M0-02 escalated. Gate 1 took 31.4 s, cost unreported. CI failed in Clippy with E0463. No successful baseline yet.
- 2026-12-18 — M0-02-r accepted. Cold 12,942 s, sample round-trip passed. Warm rebuild split per Gate 2. Two Codex calls took 97.3 s, cost unreported. Full suite pending.
- 2026-12-18 — M0-03 accepted. Integration map reviewed against save_job.rs and control.rs. Two Codex calls took 98.3 s, cost unreported. Docs only, suite pending.
- 2026-12-18 — M0-02b accepted. Warm release rebuild 6,828 s. Gate 2 timestamp corrected from raw CSV. Two Codex calls took 95.2 s, cost unreported. Suite pending.
- 2026-12-18 — M0-04 escalated. Architect item error. Omitted control_job, file_load_ui_tests and wasm. No build ran. Two Codex calls took 81.4 s, cost unreported. Retry M0-04-r.
- 2026-12-18 — M0-04-r escalated after four 900 s stalls. Gate 1 approved in 33.6 s, cost unreported. Three cloud unit tests passed. UI build interrupted. Local idle limit now 3600 s and test limit 7200 s.
- 2026-12-19 — M0-04-r-r escalated. Project configuration missed Rust test files. Pre-fix build took 220 min 14 s but ran no matching test. Gate 1 took 44.8 s, cost unreported. Three cloud and 324 UI tests passed on the implementation. Remaining checks pending.
- 2026-12-21 — M0-04-r-r-r parked by owner after interruption. The correction commit is preserved. No new build, verification or rerun performed during handoff.
