ITEM: M0-07 — Rehearse a clean upstream merge, a deliberate conflict and recovery in a disposable clone
TIER: 2
KIND: docs
USER-SPEC: .forge/cloud-spec.md (locked 2026-12-18)
GATE-EFFORT: medium
risk: high
SYMPTOM: The fork needs evidence that local changes survive upstream updates.

Use only cached Git objects in a disposable local clone with no external remotes. Test normal ancestry, representative local fix retention, deliberate conflict, abort and recovery. Prove source refs stay unchanged. Record commands and outcomes in docs/cloud/merge-rehearsal.md.

Read .forge/cloud-spec.md and AGENTS.md. Work on the fork only. No upstream writes, issues, PRs, pushes or Forge edits by roles. Leave Git publication to the runner.
