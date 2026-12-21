# SolidCraft cloud projects

## Current position
- 2026-12-21 — USER PAUSE. M0-04-r-r-r parked as escalated after power failure. The owner confirmed all processes stopped. Stale lock released. Code remains on forge/M0-04-r-r-r at 266105f772. Item history is on dev.

## Standing rules
- Use E:/SolidCraft-builds/Build-SolidCraft.ps1 for new isolated Windows release builds. Preserve shared caches and successful targets. Keep failure logs outside disposable targets.
- runner synced to d3855c2 on 2026-12-18. F301 nudge confirmed. Allow six hours locally for M0-04-r-r-r including its isolated compile. Review after acceptance. Use the CI profile for focused checks.
- Follow .forge/cloud-spec.md, CLAUDE.md and AGENTS.md. Work only in LRGEX/solidcraft. Upstream is read-only. Fetch and rehearse merges locally. Never open upstream issues or PRs, comment or push.
- Forge works on dev. Keep main stable. No changes to Forge itself. Give the user a specification for the Forge Architect if needed.
- Use Codex GPT-6.3 Astra medium at both gates, including tier 2. Use Pi with OpenCode Go DeepSeek V4.1 Flash for all roles.
- Use backticked IDs in Next action and descriptive ITEM lines for Control Room. Review test scope before each implementation.

## Design intake
- I1 — “you don't run any items until I lock the spec with you” — lock received on 2026-12-18.
- I2 — “starting with OneDrive” — isolate adapters for future providers.
- I3 — “we use the same what is already there” and “always there” — permanent native integration.
- I4 — “our fork only” — restrict maintenance to the fork.

## Decisions
- 2026-12-18 — User locked .forge/cloud-spec.md and authorized Batch 1. Product changes require explicit approval.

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

## Backlog
- M1 personal OneDrive sync, then M2 project browser and revision history. See the locked spec.

## Next action
1. USER PAUSE — Do not resume any Forge item until the user confirms the new computer is ready and authorizes resumption.
2. `M0-04-r-r-r` — Only after release, fetch origin/dev and origin/forge/M0-04-r-r-r. Verify 266105f772 and the recovered built range before planning recovery. Tune the new PC and check clang for wasm. Correction verification, audit and Gate 2 remain outstanding. Never merge the parked branch as accepted.
3. `M0-05` — Generate a thumbnail and interactive GLB preview from a two-part assembly without changing it.
4. `M0-06` — Register fork changes and test local saves, reopening and preview integrity.
5. `M0-07` — Rehearse a clean upstream merge, a deliberate conflict and recovery in a disposable clone.
6. `M0-08` — Check upstream weekly or on request and produce a tested Windows installer only for changed code.

## Metrics
- 2026-12-18 — M0-01 · accepted after one correction · CI later failed in Clippy · three Codex calls, 89.7 s, cost unreported.
- 2026-12-18 — M0-02 escalated. Gate 1 took 31.4 s, cost unreported. CI failed in Clippy with E0463. No successful baseline yet.
- 2026-12-18 — M0-02-r accepted. Cold 12,942 s, sample round-trip passed. Warm rebuild split per Gate 2. Two Codex calls took 97.3 s, cost unreported. Full suite pending.
- 2026-12-18 — M0-03 accepted. Integration map reviewed against save_job.rs and control.rs. Two Codex calls took 98.3 s, cost unreported. Docs only, suite pending.
- 2026-12-18 — M0-02b accepted. Warm release rebuild 6,828 s. Gate 2 timestamp corrected from raw CSV. Two Codex calls took 95.2 s, cost unreported. Suite pending.
- 2026-12-18 — M0-04 escalated. Architect item error. Omitted control_job, file_load_ui_tests and wasm. No build ran. Two Codex calls took 81.4 s, cost unreported. Retry M0-04-r.
- 2026-12-18 — M0-04-r escalated after four 900 s stalls. Gate 1 approved in 33.6 s, cost unreported. Three cloud unit tests passed. UI build interrupted. Local idle limit now 3600 s and test limit 7200 s.
- 2026-12-19 — M0-04-r-r escalated. Project configuration missed Rust test files. Pre-fix build took 220 min 14 s but ran no matching test. Gate 1 took 44.8 s, cost unreported. Three cloud and 324 UI tests passed on the implementation. Remaining checks pending.
- 2026-12-21 — M0-04-r-r-r parked by owner after interruption. The correction commit is preserved. No new build, verification or rerun performed during handoff.
