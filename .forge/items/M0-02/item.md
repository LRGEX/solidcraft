ITEM: M0-02 — Build and launch the untouched Windows app and measure cold and incremental builds
TIER: 1
KIND: docs
USER-SPEC: .forge/cloud-spec.md (locked 2026-12-18)
GATE-EFFORT: medium
SYMPTOM: Build cost and launch viability are unknown.

Record commands, toolchain, hardware, timings, peak memory and cache bytes in docs/cloud/windows-baseline.md. Use an isolated target and pinned source. Never delete user caches. Verify local sample open, save and reopen on a copy. Follow agent-tools and performance skills. Report blockers honestly.

Read .forge/cloud-spec.md and AGENTS.md. Work on the fork only. No upstream writes, issues, PRs, pushes or Forge edits by roles. Leave Git publication to the runner.

Measure only in the builder phase. The investigator should identify the commands and constraints without compiling. Do not start a competing build during cargo xtask ci. Check free space and process load before measurement. Use a fresh isolated target on E:, bounded jobs, and short progress checks to avoid watchdog expiry. No cache deletion, installer publication or changes to the pinned sources. Keep launch tokens out of all logs. Record missing evidence as a blocker.
