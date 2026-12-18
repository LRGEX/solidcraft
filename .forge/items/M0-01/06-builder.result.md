Changed `docs/cloud/fork-baseline.md` only (correction commit `334add0d08`) to close the gate2 rejection and the two minor findings:

- Rewrote the isolation/UI bullet to match `.forge/cloud-spec.md` Release boundary: SolidCraft branding and local behavior, always-on in every Windows release via existing controls/theme/layout, no toggle/compile-out/new workspace/title-bar additions/custom widgets, **Projects permanently visible**, sign-in required only to perform cloud operations, and permanent integration proven signed out.
- Marked the `dev` row and paragraph as pre-M0-01 (tip `961668d8…`, before this document's commit) and noted branch tips advance, so recorded values no longer claim immutability.
- Verified with `git status --porcelain --untracked-files=all` (only doc file outside runner `.forge` files) and `git diff --name-status -M` before commit. Docs-only item: no test file, no build or network operation.

Per-finding replies:
- Gate2 REJECT (signed-in exposure contradiction): fixed.
- Minor 1 (`dev` row mutable): fixed.
- Minor 2 (Release boundary UI constraints): fixed.

## LESSONS PROPOSED
- In a pin doc authored on the cited mutable branch, qualify the branch-tip row as pre-item or exclude it from an "immutable" table; the doc's own commit moves the tip.

DONE 334add0d08
