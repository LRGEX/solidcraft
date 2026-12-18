What changed:
- Added `docs/cloud/fork-baseline.md` only. It records the pinned immutable SHAs (`main`/`origin/main` = `dbdaf90bae72c43232a34de54225f803f116dc90`, cached `upstream/main` = `e9b7d4e95d5f8b7b14340bd4392707bfa109b595`, `dev` = `961668d8fd36bd27748856429efd7d99c0f1877c`), remote URLs/roles, corrected local-only verification commands (separate `git rev-parse --verify` calls and `git status --porcelain --untracked-files=all` before staging), both the documented Windows cross-build command (`docs/building.md:28`) and native MSVC packaging entry point (`packaging/windows/package.ps1 -Arch x64`) with build evidence reserved for M0-02, isolation/integration rules from the locked spec, the Sunday 03:17 Riyadh schedule with manual-request exception, and explicit later-work ownership M0-02 through M0-08.
- Commit `7245fc8ac9` on `dev`; staged explicit path only. No build, network, remote, Forge, or Cargo operations performed.

Test radius results:
- KIND docs item: no test files, no test commands, and no REGRESSION lines. Verified `git diff --cached --name-status -M` showed only `A	docs/cloud/fork-baseline.md`. Working tree is clean apart from pre-existing untracked `.forge/` runner bookkeeping.

## LESSONS PROPOSED
- For docs items, `git status --porcelain --untracked-files=all` is needed to see the new file before staging because `git diff` omits untracked paths (Gate 1).
- `git rev-parse --verify` should be run separately per ref when checking full SHAs; combined invocation can hide which ref failed.

DONE 7245fc8ac9
