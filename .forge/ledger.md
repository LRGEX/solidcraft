# SolidCraft cloud projects

## Current position
- 2026-12-18 — M0-02 escalated after incomplete release linking. Fork branch escalated/M0-02 preserves d26cba0896. M0-02-r will retry with a longer local builder limit.

## Standing rules
- runner synced to d3855c2 on 2026-12-18. Use shared default roles. Check the local builder timeout after M0-02-r.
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
| 2 | item | M0-02>M0-02-r | 1 | | Build and launch the untouched Windows app and measure cold and incremental builds |
| 3 | item | M0-03 | 2 | | Trace save, open, linked files, meshes and existing UI controls for cloud projects |
| 4 | item | M0-04 | 3 | | Add permanent desktop cloud integration boundaries and isolate OneDrive behind a Rust interface |
| 5 | item | M0-05 | 4 | | Generate a thumbnail and interactive GLB preview from a two-part assembly without changing it |
| 6 | item | M0-06 | 5 | | Register fork changes and test local saves, reopening and preview integrity |
| 7 | item | M0-07 | 6 | | Rehearse a clean upstream merge, a deliberate conflict and recovery in a disposable clone |
| 8 | item | M0-08 | 7 | | Check upstream weekly or on request and produce a tested Windows installer only for changed code |

## Backlog
- M1 personal OneDrive sync, then M2 project browser and revision history. See the locked spec.

## Next action
1. `M0-02-r` — Measure cold and warm Windows builds and verify launch, save and reopen.
2. `M0-03` — Trace save, open, linked files, meshes and existing UI controls for cloud projects.
3. `M0-04` — Refine crate and importer checks using M0-03 before implementing the permanent cloud interface.
4. `M0-05` — Generate a thumbnail and interactive GLB preview from a two-part assembly without changing it.
5. `M0-06` — Register fork changes and test local saves, reopening and preview integrity.
6. `M0-07` — Rehearse a clean upstream merge, a deliberate conflict and recovery in a disposable clone.
7. `M0-08` — Check upstream weekly or on request and produce a tested Windows installer only for changed code.

## Metrics
- 2026-12-18 — M0-01 · accepted after one correction · CI later failed in Clippy · three Codex calls, 89.7 s, cost unreported.
- 2026-12-18 — M0-02 escalated. Gate 1 took 31.4 s, cost unreported. CI failed in Clippy with E0463. No successful baseline yet.
