## Audit — M0-01 (unaudited round 2, commit `334add0d08`)

**Q1 — Claim: docs/cloud/fork-baseline.md pins the fork baseline, remote roles, verification commands, Windows entry points, isolation rules from the lock, and later M0 work; no build is claimed.**
PASS — verified independently at file:line and against live git state:

- Immutable SHAs (`docs/cloud/fork-baseline.md:9-20`): main = origin/main = `dbdaf90bae72c43232a34de54225f803f116dc90`; cached upstream/main = `e9b7d4e95d5f8b7b14340bd4392707bfa109b595`; merge-base(main, upstream/main) = `dbdaf90…`; counts 10 ahead / 0 behind; `dev` row (`:16`) correctly marked pre-M0-01 (`961668d8…`, 3 commits at pinning) and explicitly non-immutable; current `dev` is `334add0d08` (5 commits ahead of main) — the qualification matches reality.
- Ancestry checks: `git merge-base --is-ancestor dbdaf90…` true for main, origin/main, upstream/main; `git merge-base main dev` = `dbdaf90…`.
- Remote roles (`:22-32`): `origin` = `https://github.com/LRGEX/solidcraft.git`, `upstream` = `https://github.com/tangency-labs/solidcraft.git` (fetch+push URLs), matching `git remote -v`; policy states upstream read-only. Matches `.forge/cloud-spec.md` Fork maintenance.
- Verification commands (`:36-66`): `git rev-parse --verify '<ref>^{commit}'` run separately per ref (Gate 1 correction applied); `git status --porcelain --untracked-files=all` present and explained (Gate 1 correction applied). All commands read-only.
- Windows entry points (`:70-88`): cross-build command matches `docs/building.md:28` verbatim; `packaging/windows/package.ps1 -Arch x64` exists, defaults to x64 (`package.ps1:42`), and builds app + CLI + launcher via MSVC (`:89`). No build success claimed (`:6-7`, `:72-74`).
- Isolation/integration rules (`:92-129`): bullet 4 now says "Keep SolidCraft branding and local behavior, and build cloud projects into every Windows desktop release… Keep Projects permanently visible and require sign-in only to perform cloud operations; prove permanent integration works signed out" — matches `.forge/cloud-spec.md` Release boundary and resolves Gate 2's rejection. Sunday schedule `17 0 * * 0` / 03:17 Riyadh or manual request preserved (Gate 1 note). Later-work list (`:137-154`) matches ledger M0-02…M0-08.
- Scope: `git diff --name-status 961668d8..334add0d` = only `A docs/cloud/fork-baseline.md`; working tree clean outside runner `.forge` files.

**Test commands + results:** none applicable — docs-only item; no test files added or changed, no Cargo/network operations needed (Gate 1 explicitly states none needed). No fail-before file expected. No mutation proofs present (`SYMPTOM:` is not `test hygiene`).

**Test-quality note:** N/A (documentation-only; the document's commands and quoted file:line references were re-run/read above and all resolve).

**Q2 findings**

- Blocker: none.
- Major: none.
- Minor:
  1. `docs/cloud/fork-baseline.md:9` heading "Immutable baseline SHAs" still contains the qualified non-immutable `dev` branch-tip row (`:16`); behaviour is correct and the row is explicitly labelled pre-M0-01, but the heading could be "Baseline SHAs at pinning".
  2. Isolation bullet (`:92-103`) is dense but faithful to the lock; no action needed.

No behaviour changes outside the doc; no deps, no protection violations, no Forge edits or network actions in the diff.

## LESSONS PROPOSED
- A baseline-pin table that includes a live branch tip should name the heading "at pinning" rather than "immutable" so later readers do not cite the tip as a fixed SHA. (Evidence: M0-01 gate2 minor on `dev` row.)

VERDICT: ACCEPT
