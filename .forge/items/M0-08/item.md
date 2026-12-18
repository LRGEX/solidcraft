ITEM: M0-08 — Check upstream weekly or on request and produce a tested Windows installer only for changed code
TIER: 2
KIND: code
USER-SPEC: .forge/cloud-spec.md (locked 2026-12-18)
GATE-EFFORT: medium
risk: high
TEST-CMD: cargo xtask ci
SYMPTOM: The fork needs controlled updates without redundant builds.

Implement the locked maintenance policy in the fork only. Test schedule, unchanged skip, deduplication, stale heads, failure retention, conflict and rollback with fixtures. Verify installer and checksum off production. Never deploy, change repository permissions, merge main or contact upstream during implementation.

Read .forge/cloud-spec.md and AGENTS.md. Work on the fork only. No upstream writes, issues, PRs, pushes or Forge edits by roles. Leave Git publication to the runner.
