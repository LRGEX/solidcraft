ITEM: M0-06 — Register fork changes and test local saves, reopening and preview integrity
TIER: 1
KIND: code
USER-SPEC: .forge/cloud-spec.md (locked 2026-12-18)
GATE-EFFORT: medium
TEST-CMD: cargo xtask ci
SYMPTOM: Upstream merges need a reliable record of affected files and regression coverage.

Record owner, rationale, files, regression test and retirement condition for each change. Exercise signed-out save and reopen, linked references and preview integrity in existing test areas. Keep real providers out of these tests.

Read .forge/cloud-spec.md and AGENTS.md. Work on the fork only. No upstream writes, issues, PRs, pushes or Forge edits by roles. Leave Git publication to the runner.
