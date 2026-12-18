# SolidCraft fork baseline

Pinned for M0-01 on 2026-12-18 from the locked specification in
`.forge/cloud-spec.md`. This document records the starting point and the local
boundaries for cloud integration. It records no build or launch result.

## Immutable baseline SHAs

| Ref at pinning | Full commit SHA | Role |
|---|---|---|
| `main` / `origin/main` | `dbdaf90bae72c43232a34de54225f803f116dc90` | Fork release baseline; stable `main` |
| cached `upstream/main` | `e9b7d4e95d5f8b7b14340bd4392707bfa109b595` | Read-only upstream reference; 10 commits ahead of the baseline, 0 commits behind |
| `dev` at pinning (pre-M0-01) | `961668d8fd36bd27748856429efd7d99c0f1877c` | Forge development branch tip before this document's commit; 3 commits ahead of the baseline. A branch tip is not immutable: later Forge commits advance it |

The baseline equals local `main` and `origin/main`. It is an ancestor of
cached `upstream/main` (`git merge-base main upstream/main` is
`dbdaf90bae72c43232a34de54225f803f116dc90`; `git rev-list --count
dbdaf90bae72c43232a34de54225f803f116dc90..upstream/main` is `10`). It is also
the merge base of `main` and `dev`; at pinning, `main..dev` contained the three
Forge/spec commits before this document's commit. Cached `upstream/main` may be
stale: this pinning performed no fetch or other network operation.

## Remote roles

| Remote | Fetch URL | Push URL configured | Permitted role |
|---|---|---|---|
| `origin` | `https://github.com/LRGEX/solidcraft.git` | `https://github.com/LRGEX/solidcraft.git` | Fork work; the only repository where changes and publications are allowed |
| `upstream` | `https://github.com/tangency-labs/solidcraft.git` | `https://github.com/tangency-labs/solidcraft.git` | Read-only upstream reference; never push, open issues or PRs, or comment |

The `upstream` push URL exists in Git configuration but is not permission:
policy treats `upstream` as read-only.

## Local verification commands

Run from the repository root, with no network access:

```sh
git rev-parse --verify 'main^{commit}'
git rev-parse --verify 'origin/main^{commit}'
git rev-parse --verify 'upstream/main^{commit}'
git rev-parse --verify 'dev^{commit}'
git merge-base --is-ancestor dbdaf90bae72c43232a34de54225f803f116dc90 main
git merge-base --is-ancestor dbdaf90bae72c43232a34de54225f803f116dc90 origin/main
git merge-base --is-ancestor dbdaf90bae72c43232a34de54225f803f116dc90 upstream/main
git merge-base main upstream/main
git rev-list --count dbdaf90bae72c43232a34de54225f803f116dc90..upstream/main
git rev-list --count upstream/main..dbdaf90bae72c43232a34de54225f803f116dc90
git merge-base main dev
git log --oneline main..dev
git remote -v
```

Before runner staging, verify the new file with:

```sh
git status --porcelain --untracked-files=all
git diff --name-status -M
```

`git diff` alone omits untracked files, so `git status --porcelain
--untracked-files=all` is required to see the new document before it is staged.

## Windows build entry points

These are documented entry points only; this baseline was not built here. Build
and launch measurements belong to M0-02 (`docs/cloud/windows-baseline.md`).

- Documented Windows cross-build command (`docs/building.md:28` at the
  baseline):

  ```sh
  cargo xwin build --release --target x86_64-pc-windows-msvc -p solidcraft
  ```

- Native Windows release packaging: `packaging/windows/package.ps1` (default
  `-Arch x64`; builds the app, CLI and launcher with the MSVC toolchain):

  ```powershell
  pwsh packaging/windows/package.ps1 -Arch x64
  ```

The root `rust-toolchain.toml` pins Rust `1.99.1`; the workspace `Cargo.toml`
declares `rust-version = "1.98"`.

## Isolation and integration rules

From `.forge/cloud-spec.md` and the standing fork rules in `.forge/ledger.md`
and `CLAUDE.md`:

- Work only in the fork, `LRGEX/solidcraft`. Use `dev` for Forge development and
  `main` for stable releases.
- Upstream is read-only. Read-only fetches from `tangency-labs/solidcraft` and
  isolated rehearsals are allowed. Never open upstream issues or PRs, comment,
  or push upstream. Roles perform no network or remote operations.
- Do not edit Forge files. Leave Git publication to the runner.
- Preserve geometry, solver, native formats and ordinary saves. Keep ordinary
  local saves independent of cloud services. Keep SolidCraft branding and local
  behavior, and build cloud projects into every Windows desktop release: always
  expose the feature using existing UI controls, icons, theme, terminology and
  layout, with no toggle, compile-out switch, new workspace, title-bar additions
  or custom widgets. Keep Projects permanently visible and require sign-in only
  to perform cloud operations; prove permanent integration works signed out.
- Keep desktop integration edits in a documented list of upstream files.
  Independent Rust crates hold the project index, SQLite queue, revision
  manifests, preview conversion and provider adapters. Keep SDK types out of
  CAD code, and place provider behaviour behind a storage-provider interface
  using opaque remote IDs and capability checks.
- Maintain a change register with changes, owners, reasons, affected files,
  regression tests and retirement conditions.
- Start each candidate from stable fork `main` and merge the exact upstream SHA
  normally. Preserve ancestry and local fixes; never reset the fork or reapply
  duplicate patches.
- Check upstream `main` and stable releases together on Sundays at 03:17 Riyadh
  (00:17 UTC, cron `17 0 * * 0`) or on manual request. No other polling. Resolve
  tags to commits, record both SHAs, serialize and deduplicate, and skip
  unchanged inputs before building.
- Candidate jobs run on disposable runners with read-only permissions, no
  production credentials and isolated caches, using pinned actions. Keep write
  credentials out of candidate jobs; use a scoped GitHub App token for PR
  creation where downstream workflows must trigger. Keep real-provider tests
  separate on trusted builds with disposable test accounts.
- Auto-merge ordinary green PRs with a merge commit only while the tested base
  and candidate are current. Never choose ours or theirs globally. Retain the
  last working installer, back up the local index before migrations, and follow
  the recovery drill in the spec.

## Later work

Later M0 items own everything beyond this pin and boundary record:

- M0-02 — build and launch the untouched Windows app; measure cold and
  incremental builds; own `docs/cloud/windows-baseline.md`.
- M0-03 — trace save, open, linked files, meshes and existing UI controls;
  own `docs/cloud/integration.md`.
- M0-04 — add permanent desktop cloud integration boundaries and isolate
  OneDrive behind a Rust interface.
- M0-05 — generate a thumbnail and interactive GLB preview from a two-part
  assembly without changing it.
- M0-06 — register fork changes and test local saves, reopening and preview
  integrity.
- M0-07 — rehearse a clean upstream merge, a deliberate conflict and recovery
  in a disposable clone; own `docs/cloud/merge-rehearsal.md`.
- M0-08 — check upstream weekly or on request and produce a tested Windows
  installer only for changed code.
