# Gate 2 request — item M0-03 (2026-12-18T08:42:07.802Z)

Ledger: .forge/ledger.md — read it together with this request.
Gate rules live in CLAUDE.md at the repo root.

## Input 1

### Audit verdict

Q1 — Does it fix the item completely?

Claim: M0-03 asks for a documentation map of the desktop integration points (save success/failure, linked assembly open, command calls, tessellation, thumbnails, UI controls, worker patterns) and proposed hooks/tests in `docs/cloud/integration.md`, reviewed against `.forge/cloud-spec.md` and Gate 1 notes. **PASS.**

Evidence: the diff adds only `docs/cloud/integration.md` (387 lines; `git show --name-status 01bc56038a` shows `A docs/cloud/integration.md`), no code or tests. I independently spot-checked the document's file:line and symbol claims against the tree (only the doc changed since `c5ef14e55a`, so the cited SHA is still accurate):

- Save path: `toolbar.rs:1080/1104/1109/1113/1199`, `lib.rs:2342/2484-2487/2516`, `control.rs:981/989/994/1750`, `save_job.rs:154/204/235/310/355/456/517/538/539/547/555/716/739/743/820/1008`, `file.rs:70/157/2437/2960/2996/3318/3408/3599/4339/4357/4498/4572/4608/4934` all match symbols at/near the cited lines.
- Save failure: `write()` prechecks at `file.rs:3318+` match (`vfs::check`, `moved_uncaptured`, `disk_changed`, `overwrite`, `check_written_component_cycles` warning-only, `mark_saved` at 3717); `save_job.rs:555` `app.disk_prompt = true`; `control.rs:157` `!watch.subscribed()` early return; `post_design_saved_for`/`post_design_saved` and `post_background_saved` (2607) all match.
- Linked open: `file_load.rs:895/981/1512/1665/1697/2095/2134/2181/2353/2800/2828/2894/3104/3185`, `documents.rs:1750/2767/2854`, `lib.rs:3156/5330/5367/5386`, `design_link.rs:100/178/207/232/797`, `component_link.rs:88/117/132/209/251/913/943/4572/5509/7132`, `design.rs:1746` all match.
- Commands/workers/UI: `cmd/mod.rs:830` `command_specs()` and `:1060` `find_command()` (doc says "around 826/1055"; both exist as described), `engine-app/src/lib.rs:14` `install()`, `worker.rs:6/14`, `progress.rs:16/76/177`, `eval.rs:795/1069/1234`, `thumbnail.rs:57/66/78/141`, `capture.rs:63/184/314`, `gpu.rs:189/252`, `home.rs` refs, `ui-kit` controls and `container.rs:539` (`Surface`)/`:640` (`Container`), `theme/src/lib.rs:1051` `Tokens` all verified.
- Proposals in §6/§7 match Gate 1 notes (always-on observer, `DocumentWatch` subscriber-gated, active/background/programmatic saves, exactly-once without subscribers, zero on failure, local saves independent, preview deferred to M0-05).

Test commands + results: none run — the diff contains no code or test files and `state.json` records "docs: 1 files, no fail-before"; there is no `NN-failbefore.result.md` in the item folder (expected for KIND: docs). Verification was read-only `sed`/`grep` against the working tree.

Test-quality note: no tests are part of M0-03; §7 proposes concrete test locations and invariants for M0-04/M0-05.

Q2 — Does it introduce anything?
No behaviour change, no scope creep, no weakened/deleted tests or docs, no protection violation. The only artifact is the requested doc under `docs/cloud/integration.md`.

- Minor: a few line references are off by 2–5 lines or use "around" (`control.rs:123` vs `post_open_close` at 125; `cmd/mod.rs` "826/1055" vs 830/1060; `control.rs:2900-2970` vs `execute_background` starting at 2845). Not material; all named symbols exist and are within a few lines.

## LESSONS PROPOSED
- Docs that cite source line numbers should name the pinned commit SHA (as done here) so drift is directly checkable at audit.

VERDICT: ACCEPT

## Input 2

### Builder

last line: DONE 01bc56038a

## Item

ITEM: M0-03 — Trace save, open, linked files, meshes and existing UI controls for cloud projects
TIER: 1
KIND: docs
USER-SPEC: .forge/cloud-spec.md (locked 2026-12-18)
GATE-EFFORT: medium
SYMPTOM: Integration points have not been verified.

Document source paths and symbols in docs/cloud/integration.md. Follow a successful save and failed save, linked assembly open, command calls, component tessellation, thumbnail and UI paths. Map existing controls and worker patterns. Propose minimal hooks and tests. Review with the Architect before M0-04.

Read .forge/cloud-spec.md and AGENTS.md. Work on the fork only. No upstream writes, issues, PRs, pushes or Forge edits by roles. Leave Git publication to the runner.

---
Decision: reply with the decision line as exactly one of:
APPROVE (optionally followed by — <short note>)
REJECT: <reason>
ASK_USER: <question>
The runner writes .forge/items/M0-03/05-gate2.decision.md from this reply.
A preamble may come before the decision line and notes may follow it, but output the decision line EXACTLY ONCE — a second, different decision line makes the decision unparseable. If you APPROVE a plan that changes the item's scope from item.md (re-scope), the notes MUST state the amended scope in full, starting with AMENDED SCOPE:
(the decision file number must match this request: 05)
