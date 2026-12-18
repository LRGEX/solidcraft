# Gate 1 request — item M0-01 (2026-12-18T01:10:41.792Z)

Ledger: .forge/ledger.md — read it together with this request.
Gate rules live in CLAUDE.md at the repo root.

## Input 1

### Investigator packet

ITEM / TIER
M0-01 — Pin the Windows fork baseline and document where cloud integration belongs · TIER 1 · KIND docs

SYMPTOM
Missing deliverable (docs task, not a runtime bug). MEASURED: `ls -la docs/cloud` exits 2: `No such file or directory`; `git status --porcelain` shows only pre-existing untracked `.forge/items/M0-01/*`, `.forge/runner.lock`; HEAD `961668d8fd36bd27748856429efd7d99c0f1877c` on `dev`. No `docs/cloud/fork-baseline.md` exists.

ROOT CAUSE
Document absent; baseline facts exist only in Git and `.forge/cloud-spec.md`. MEASURED with Git:
- `git rev-parse main origin/main upstream/main` → `dbdaf90bae72c43232a34de54225f803f116dc90`, `dbdaf90bae72c43232a34de54225f803f116dc90`, `e9b7d4e95d5f8b7b14340bd4392707bfa109b595`.
- `git merge-base --is-ancestor dbdaf90... main` / `origin/main` / `upstream/main` → all exit 0. `git merge-base main upstream/main` = `dbdaf90...`; `git rev-list --count dbdaf90..upstream/main` = 10, reverse = 0. So baseline equals local `main` and `origin/main`, is an ancestor (10 commits behind) of cached `upstream/main`, and `dev` is 3 commits ahead of it (`git merge-base main dev` = `dbdaf90...`; `git log --oneline main..dev` lists 3 Forge/spec commits).
- `git remote -v`: `origin https://github.com/LRGEX/solidcraft.git` (fork, fetch/push); `upstream https://github.com/tangency-labs/solidcraft.git` (fetch/push URL configured, but policy is read-only — never push upstream).
- Windows build entry point at baseline, MEASURED via `git show dbdaf90:docs/building.md`: line 28 `Windows builds: cargo xwin build --release --target x86_64-pc-windows-msvc -p solidcraft`. Release packaging entry point is `packaging/windows/package.ps1` (`-Arch x64`, header lines 1–39; native MSVC build starts line 72 onward).
- Integration boundaries and isolation rules in `.forge/cloud-spec.md`: lines 22–26 (desktop integration in documented upstream files; independent Rust crates; provider interface; change register); 52–54 (LRGEX only, dev vs main, read-only upstream fetches/rehearsals, never upstream issues/PRs/comments/push, scheduled checks only, preserve ancestry/no reset); 58–64 (trusted candidate, no write credentials in candidate jobs, disposable read-only runners, no prod credentials, isolated caches, pinned actions, separate real-provider tests, recovery drill). Also ledger/CLAUDE: no Forge edits.

INVESTIGATOR AGREEMENT
single investigator

PLAN + TEST RADIUS
- Create only `docs/cloud/fork-baseline.md` (new file). Record immutable full SHAs: fork baseline `dbdaf90bae72c43232a34de54225f803f116dc90` (local `main` = `origin/main`), cached `upstream/main` `e9b7d4e95d5f8b7b14340bd4392707bfa109b595` (baseline ancestor, 10 ahead), `dev` `961668d8fd36bd27748856429efd7d99c0f1877c` (3 commits on baseline), plus remote names/URLs/roles.
- Include local-only verification commands/results: `git rev-parse --verify main^{commit} origin/main^{commit} upstream/main^{commit}`, `git merge-base --is-ancestor ...`, `git merge-base main upstream/main`, `git rev-list --count ...`, `git remote -v`, `git status --porcelain`. State cached `upstream/main` may be stale; no fetch/network by roles.
- Record Windows build entry point from `docs/building.md:28` and packaging script `packaging/windows/package.ps1`, explicitly marked "not built here; build/launch measurements belong to M0-02 `docs/cloud/windows-baseline.md`".
- Record isolation rules and integration boundaries from `.forge/cloud-spec.md:22-26,52-64`, ledger/CLAUDE: fork-only, no upstream writes/issues/PRs/comments/pushes, no network/remote operations by roles, no Forge edits, isolated disposable rehearsals/caches/pinned actions, scheduled checks only, preserve ancestry/no reset/duplicate patches, maintain change register.
- Identify later work explicitly: M0-02 `docs/cloud/windows-baseline.md`; M0-03 `docs/cloud/integration.md`; M0-04 permanent boundaries/OneDrive interface; M0-05 GLB/thumbnail proof; M0-06 change register/regression; M0-07 `docs/cloud/merge-rehearsal.md`; M0-08 maintenance/installer. REGRESSION: NO test file — KIND docs; verification command `git diff --name-status -M`, expected only `A	docs/cloud/fork-baseline.md` (runner bookkeeping untracked). No existing suites affected; no test/cargo run needed.

ALTERNATIVES CONSIDERED
- Put boundary content in `docs/cloud/integration.md` now — rejected: M0-03 owns that file/item, and M0-01 permits only `docs/cloud/fork-baseline.md`.
- Pin `dev` HEAD `961668d8fd` or merge upstream `e9b7d4e95d` — rejected: spec pins stable `main`; `dev` contains Forge scaffolding and upstream head is 10 commits ahead awaiting normal candidate process.

RISK / BLAST RADIUS
Only a new markdown file; no code, build, config, generated doc, schema, or existing file changes. Must NOT modify `.forge/`, ledger, spec, or existing docs; must NOT run git fetch/push or claim a successful build; upstream remote push URL exists in config but must be documented as policy read-only, not as permitted write.

QUESTION FOR ARCHITECT
For "Windows build entry point", should `fork-baseline.md` name only the documented cross-compile command `docs/building.md:28` (`cargo xwin build ...`) or also list native Windows release packaging `packaging/windows/package.ps1 -Arch x64` (default in plan: list both, with M0-02 owning actual build evidence)?

## LESSONS PROPOSED
- M0 baseline `dbdaf90` equals local `main` and `origin/main`, is ancestor of cached `upstream/main` `e9b7d4e95d` (10 commits ahead), while `dev` is 3 Forge/spec commits ahead; verify with `merge-base --is-ancestor` before relying on remote refs.
- `docs/building.md:28` names `cargo xwin build --release --target x86_64-pc-windows-msvc -p solidcraft`; native Windows release packaging also exists at `packaging/windows/package.ps1` (`-Arch x64`), and `rust-toolchain.toml` pins 1.99.1 while `Cargo.toml` rust-version is 1.98.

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
The runner writes .forge/items/M0-01/02-gate1.decision.md from this reply.
A preamble may come before the decision line and notes may follow it, but output the decision line EXACTLY ONCE — a second, different decision line makes the decision unparseable. If you APPROVE a plan that changes the item's scope from item.md (re-scope), the notes MUST state the amended scope in full, starting with AMENDED SCOPE:
(the decision file number must match this request: 02)
