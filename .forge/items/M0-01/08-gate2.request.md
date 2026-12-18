# Gate 2 request — item M0-01 (2026-12-18T01:16:04.207Z)

Ledger: .forge/ledger.md — read it together with this request.
Gate rules live in CLAUDE.md at the repo root.

## Input 1

### Audit verdict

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

## Input 2

### Audit verdict

Q1 — Does it fix the item completely? **PASS**

Claim verified independently from code and git state at HEAD `7245fc8ac9`:

- **Single-file scope**: `git show --stat 7245fc8` and `git diff --name-status 961668d8..7245fc8` show only `A docs/cloud/fork-baseline.md` (140 lines). No Forge files, no code, no deps.
- **Baseline ancestry (item requirement)**: `dbdaf90bae72c43232a34de54225f803f116dc90` resolves to `main` and `origin/main`; `git merge-base --is-ancestor` returns 0 against `main`, `origin/main`, and cached `upstream/main` (`e9b7d4e95d5f8b7b14340bd4392707bfa109b595`), matching the doc's SHAs and table. `merge-base main upstream/main` = `dbdaf90…`; count `dbdaf90..upstream/main` = 10, reverse 0 — matches the doc.
- **Remote roles**: `git remote -v` matches both URLs in the doc's table, including the configured `upstream` push URL and the read-only policy note.
- **Locked rules**: fork-only work, `dev`/`main` roles, upstream read-only, no Forge edits, runner publication, save independence, Rust crate boundaries, storage-provider interface/opaque IDs/capability checks, change register, candidate-from-`main` normal merge, Sunday 03:17 Riyadh `17 0 * * 0` **or manual request**/no other polling, tag→SHA resolution, disposable runners/no prod creds/pinned actions/GitHub App token, real-provider tests separate, auto-merge conditions, no ours/theirs, last installer/index backup/recovery — all present in `.forge/cloud-spec.md` and faithfully carried in the doc.
- **Gate 1 notes obeyed**: both Windows build entry points present — `cargo xwin build --release --target x86_64-pc-windows-msvc -p solidcraft` matches `docs/building.md:28` verbatim; `pwsh packaging/windows/package.ps1 -Arch x64` matches the script's default `-Arch x64` and line 89 cargo build of app/CLI/launcher. Rust `1.99.1` (`rust-toolchain.toml:6`) and `Cargo.toml:12` `rust-version = "1.98"` are accurate. `git rev-parse --verify` is run separately per ref; `git status --porcelain --untracked-files=all` added with the rationale about untracked files.
- **No build claim**: document states "records no build or launch result" and "documented entry points only; this baseline was not built here"; reserves evidence for M0-02. Later work M0-02…M0-08 enumerated.

Test commands + results: none applicable (docs-only item, no test files in the diff, no fail-before artifact present in the item folder; no Cargo tests needed per Gate 1).

Test-quality note: N/A — no tests added or changed; docs-only pin with no fake/mock surface.

Q2 — Does it introduce anything?

- **blocker**: none.
- **major**: none.
- **minor**:
  1. `dev` is listed in the "Immutable baseline SHAs" table at `961668d8…` with "3 commits ahead of the baseline", but the document's own commit `7245fc8` advances `dev` to 4 commits ahead. Consequently, running the documented verification commands now (`git rev-parse dev`, `git log --oneline main..dev`) does not reproduce the recorded value/text. Suggest labelling the row as pre-M0-01 `dev` or dropping `dev` from the immutable table (a branch tip is not immutable).
  2. The doc captures the integration and fork-maintenance boundaries well, but omits the lock's "Release boundary" UI constraints (keep SolidCraft branding, always-on, no toggle/compile-out/new workspace/title-bar additions/custom widgets). Optional completeness only; the item's "isolation rules" request is satisfied.

## LESSONS PROPOSED
- In a pin/baseline doc authored on the same branch it cites, a row for that mutable branch ref (`dev`) can never match after the doc's own commit lands; record branch pins as "before this commit" or exclude them from an "immutable" table.

VERDICT: ACCEPT

## Input 3

### Builder

last line: DONE 334add0d08

## Item

ITEM: M0-01 — Pin the Windows fork baseline and document where cloud integration belongs
TIER: 1
KIND: docs
USER-SPEC: .forge/cloud-spec.md (locked 2026-12-18)
GATE-EFFORT: medium
SYMPTOM: The fork needs a reproducible starting point and a written boundary for local changes.

Create docs/cloud/fork-baseline.md only. Verify dbdaf90bae72c43232a34de54225f803f116dc90 against local main, origin/main and cached upstream/main with git ancestry checks. Record immutable SHAs, remote roles, local verification commands, Windows build entry point and isolation rules from the lock. Identify later work explicitly. Do not claim a successful build. No network or remote operations by roles.

Read .forge/cloud-spec.md and AGENTS.md. Work on the fork only. No upstream writes, issues, PRs, pushes or Forge edits by roles. Leave Git publication to the runner.

---
Decision: reply with the decision line as exactly one of:
APPROVE (optionally followed by — <short note>)
REJECT: <reason>
ASK_USER: <question>
The runner writes .forge/items/M0-01/08-gate2.decision.md from this reply.
A preamble may come before the decision line and notes may follow it, but output the decision line EXACTLY ONCE — a second, different decision line makes the decision unparseable. If you APPROVE a plan that changes the item's scope from item.md (re-scope), the notes MUST state the amended scope in full, starting with AMENDED SCOPE:
(the decision file number must match this request: 08)
