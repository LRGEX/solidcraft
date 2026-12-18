ITEM: M0-02b — Measure the warm Windows rebuild using the preserved release cache
TIER: 1
KIND: docs
USER-SPEC: .forge/cloud-spec.md M0 and M0-02-r Gate 2 follow-up
GATE-EFFORT: medium
SYMPTOM: The 215 min 42 s cold build left too little time for the warm rebuild in the same four-hour builder session.

Update only docs/cloud/windows-baseline.md. Read the accepted M0-02-r report and both decisions. Verify the pinned scratch source and existing E:/solidcraft-m0-02-r-target-cold before proceeding. Reuse that cache, toolchain, profile, flags and two-job limit. Do not run another cold build. Check free space and competing processes. Only the builder measures. Make a comment-only edit in the scratch app lib.rs, verify actual recompilation, and restore only that scratch edit afterwards. Monitor periodically through thin LTO. Record exact commands, exit status, elapsed time, peak memory, cache sizes and verification evidence. Label this a warm-cache rebuild with compiler incremental compilation disabled. Check the CSV and distinguish 1,237 active samples from 1,238 total rows. Document the earlier sample verification commands without tokens. Preserve the original measurements, caches and user data.

Follow AGENTS.md and CLAUDE.md. No upstream writes, external issues, PRs, Forge edits or pushes by roles.
