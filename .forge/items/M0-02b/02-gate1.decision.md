APPROVE — The documentation-only scope and verification plan are sufficient.

- Record reconstructed cold verification commands explicitly as reconstructed equivalents. Record warm commands verbatim, without tokens.
- Apply the scratch edit before starting the timed build. Restore it even on failure and verify its original hash.
- Require Cargo compilation evidence and successful exit. A comment-only edit may produce an identical executable hash.
- Verify body and feature counts against the raw snapshots to avoid the known PowerShell array-unrolling artifact.
- Preserve the two-job limit and four-hour cap. Report any blocker with collected measurements.
- Verify the staged diff contains only `docs/cloud/windows-baseline.md`. No regression test or additional suite is required for this docs-only item.
