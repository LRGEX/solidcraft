ITEM: M0-05 — Generate a thumbnail and interactive GLB preview from a two-part assembly without changing it
TIER: 2
KIND: code
USER-SPEC: .forge/cloud-spec.md (locked 2026-12-18)
GATE-EFFORT: medium
risk: high
TEST-CMD: cargo xtask ci
SYMPTOM: Preview generation needs proof that component identity and source files survive.

Use existing display tessellation and background work. Test units, transforms, names, visibility, preview readability and unchanged source hashes. Verify orbit and component hiding with existing controls. Keep display meshes out of model decisions. Use a repository-owned sample and check asset licensing.

Read .forge/cloud-spec.md and AGENTS.md. Work on the fork only. No upstream writes, issues, PRs, pushes or Forge edits by roles. Leave Git publication to the runner.
