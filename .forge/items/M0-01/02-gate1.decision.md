APPROVE — Include both the documented Windows cross-build command and native MSVC packaging entry point. Reserve build and launch evidence for M0-02.

Correct the verification commands before documenting them. Run `git rev-parse --verify` separately for each ref. Use `git status --porcelain --untracked-files=all` to verify the new file before runner staging, since `git diff` alone omits untracked files.

Preserve the locked Sunday schedule and manual-request exception. No network operations, Forge edits, or Cargo tests are needed for this documentation-only item.
