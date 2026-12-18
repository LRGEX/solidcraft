APPROVE — Keep Cargo at two jobs throughout both builds.

- If the four-hour limit approaches, preserve measurements and report the blocker. Do not increase parallelism.
- Explicitly pass `--sample --control PORT` on first launch. Reopen the saved copy without `--sample`.
- Compare nonempty body and feature data before saving and after reopening.
- Verify the documentation-only change with `git status --short` and the staged diff. No regression test is required.
