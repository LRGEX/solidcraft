ITEM: M0-02-r — Measure a complete Windows build, warm rebuild and sample save and reopen
TIER: 1
KIND: docs
USER-SPEC: .forge/cloud-spec.md (locked 2026-12-18)
GATE-EFFORT: medium
SYMPTOM: Build cost and launch viability are unknown.

Record commands, toolchain, hardware, timings, peak memory and cache bytes in docs/cloud/windows-baseline.md. Use an isolated target and pinned source. Never delete user caches. Verify local sample open, save and reopen on a copy. Follow agent-tools and performance skills. Report blockers honestly.

Read .forge/cloud-spec.md and AGENTS.md. Work on the fork only. No upstream writes, issues, PRs, pushes or Forge edits by roles. Leave Git publication to the runner.

Measure only in the builder phase. The investigator should identify the commands and constraints without compiling. Do not start a competing build during cargo xtask ci. Check free space and process load before measurement. Use a fresh isolated target on E:, bounded jobs, and short progress checks to avoid watchdog expiry. No cache deletion, installer publication or changes to the pinned sources. Keep launch tokens out of all logs. Record missing evidence as a blocker.

RE-RUN (created by `run.ts rerun`): re-run of M0-02, escalated — builder contract: result's last line is not DONE <sha>
Base branch: dev. Gate 2 decisions: (none recorded)
Auditor results: .forge/items/M0-02/05-auditor.result.md
Gate 1 decision (newest): .forge/items/M0-02/02-gate1.decision.md
The builder may reuse the record code; the auditors judge it fresh.

Use .forge/items/M0-02/02-gate1.decision.md, 05-auditor.result.md and 06-builder.result.md as evidence. The 3600 s builder cap interrupted final link. The project now allows 4 hours for this builder. Do not impose the old limit. Use an untouched archive of dbdaf90bae72c43232a34de54225f803f116dc90 and a fresh isolated E: target. Check disk space first. Limit Cargo to 2 jobs to control memory. Keep the release profile intact. Poll regularly through thin LTO. Record exact PowerShell commands, peak process-tree working set, elapsed time and target sizes after process exit. Keep launch state isolated. Never use smoke scripts that delete user data. Prove sample open, save on a copy and reopen by comparing bodies and features. Time a warm rebuild after a comment-only edit in the scratch app crate. Do not change the repository sources. Commit only docs/cloud/windows-baseline.md.
