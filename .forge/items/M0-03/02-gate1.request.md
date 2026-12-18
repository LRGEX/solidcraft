# Gate 1 request — item M0-03 (2026-12-18T08:33:12.877Z)

Ledger: .forge/ledger.md — read it together with this request.
Gate rules live in CLAUDE.md at the repo root.

## Input 1

### Investigator packet

ITEM / TIER
M0-03 · Tier 1 · KIND docs. Deliverable is `docs/cloud/integration.md` on fork `dev` only.

SYMPTOM
Integration points unverified: the map document does not exist (MEASURED):
- `test -e docs/cloud/integration.md` → exit 1; `ls docs/cloud` shows only `fork-baseline.md` and `windows-baseline.md`.
- `rg -n -i "cloudintegration|cloud_integration|cloud hook|design\.save_failed|design\.open_failed" crates apps` → 0 hits.
- `git status --porcelain` is clean except the runner's untracked `.forge/...` files.

ROOT CAUSE
Docs-only gap, no code defect (MEASURED by the commands above): `docs/cloud/integration.md` was never written, so M0-04 has no reviewed boundary map. Every path below exists and is verified by read/grep at the cited lines; no cloud hook or integration type exists yet.

INVESTIGATOR AGREEMENT
single investigator

PLAN + TEST RADIUS
1. **Save success + failure (write in doc):** UI `toolbar.rs:1080 save()` → `save_job::start("file.save")` 1104 (Ctrl+S 3800; native menu `apps/solidcraft/src/native_menu.rs:116`); worker `save_job.rs:154` (`preview:true`, `Session::scratch()`), thread `"save"` 204, `tick` 517, `adopt_save` 538, `control::post_design_saved` 539, `also_export::after_save` 547; programmatic `SolveApp::run` (`ui-egui/src/lib.rs:2342`, save post 2484-2487, status 3159+). Engine: `file.save` (`engine/src/cmd/file.rs:157`) → `save()` 4608 → `write()` 3318 prechecks (fs, active Form, name, plugin data, `moved_uncaptured`, `read_only`, `disk_changed`; link-cycle warning only) → `write_file` 3408 → `write_bytes` 3599 → `container_bytes` 4339 (thumbnail `thumbnail::png` 4357, preview 4355) → `safe_write::write_design_atomic` (`io/src/safe_write.rs:595`, `.bak`) → `mark_saved` 3717; `write_design_container_with_thumbnail` (`io/src/design.rs:352`, PNG 669). Failed save leaves the live session untouched until adoption; `FileChangedOnDisk` opens `app.disk_prompt` (`save_job.rs:555`); tests `save_job.rs:1084,1118`; `design.saved` is success-only (`control.rs:144-171`, early return 156 when no subscriber), background saved 2607/2959, with no save-failed event.
2. **Linked assembly open (write in doc):** `pick_open_file` 5367 → `open_chosen_file` 5386 → `open_path_async` 5330 → `file_load::begin` 895 / `begin_request` 981; worker `start` 1512, thread `"file-load"` 1697, partial `"file-load-picture"` 1665, `compute` 2181, `tick` 2353 → `land_now` 2894 → `documents::adopt` 2854 / `open_tab` 2767; `documents::design_opened` 1750 (from `file_load.rs:3185`), `open_meshing::start` 3104; preview `file_load.rs:1711` → `saved_picture` 2095 → `thumbnail::render_meshes` 2134. Engine: `doc.open` (`file.rs:70`) → `open()` 2437; `read_design` 2960 → `io::read_design_file_to_open` (`io/src/design.rs:1746`); `resolve_design_links` (`component_link.rs:251` → `design_link::located`), `read_left_out_bodies` (`component_link.rs:913`; `file.rs:2640`) → `design_link::read_linked_file` 797 (`vfs::read_design_path`/limits; `LinkState` 704, `LinkProblem` 733), `opened_design` 2996 (`OpenedDesign` schema `file.rs:1679`); linked commands `component.insert_design` (`component_link.rs:88`→4572), `update_links` 117→5509, `links` 209, `relink` 132→7132; relative paths `stored/resolve/located/filed` in `design_link.rs`.
3. **Commands, tessellation, thumbnail (write in doc):** choke points `SolveApp::run` 2342 / `after_command` 2516; control `execute` (`control.rs:278`), `handle` 981, `ui_file` 1750, `save_job::start_control` 235, `DocumentWatch`; engine `Session::execute` (`engine/src/lib.rs:5615`) → registry `cmd/mod.rs:830,860,1060`, `engine-app/src/lib.rs:14`; desktop control server `apps/solidcraft/src/control_server.rs:158`; host `Services` (`ui-egui/src/lib.rs:745`; desktop `persist_design: None`, `apps/solidcraft/src/lib.rs:1421`). Tessellation: `ModelBody::mesh`/`mesh_in_place`/`cached_mesh` (`doc/src/eval.rs:795,1069,1234`), warm worker `open_meshing.rs:177,96,99`; export `export_to_stamped` (`file.rs:4934`), `export_glb` (`io/src/glb.rs:320,346`), `mesh_data` 4572, `saved_preview` 4498 (warm meshes only). Thumbnail: `thumbnail.rs` `render` 57/`render_meshes` 66/`png` 78/`exported` 141; renderer `capture.rs` install/`png_transparent` 314; desktop install `ui-egui/src/gpu.rs:189,252`; saved PNG readers `io/src/design.rs` `read_design_thumbnail*` and `design-preview` (`lib.rs:49`, `model.rs:53`); Home `home.rs:178,365`.
4. **UI controls + workers (write in doc):** existing controls: Start page `home.rs:820 show`, rail 938, `start_body` 992, recent 1070, `ui-kit/src/start_page.rs:21,150`; File menu `toolbar.rs:765`, tabs `workspace.rs:36,51`, documents `documents.rs:2767`; browser `browser.rs:392` + `ui-kit/src/browser.rs:506,878`; kit components (`panel`, `card`, `grid`, `search`, `file_preview`, `part_card`, `menu`, `confirm`, `status`), `Container`/`Surface` (`ui-kit/src/container.rs:539,640`), tokens `theme/src/lib.rs:1051`, `solidcraft_ui_text::tr!`/`assets/locales`. `browser.rs:473 cloud_panel` is point-clouds, not cloud projects. Worker pattern: plain `std::thread` + `mpsc`, named in `ui-egui/src/worker.rs` (`spawn`/`spawn_or_run`), `Progress` cancellation + `operations.rs` rows, polled in `SolveApp::logic` 5937 (ticks 5971-6000): `save_job.rs`, `file_load.rs`, `open_meshing.rs`, `also_export.rs:73,88`, `control_job.rs`, `home.rs` thumbnail thread, `render_jobs.rs`.
5. **Hooks + tests to propose in the doc (implement M0-04/M0-05):** one always-on app-level observer beside `control::post_design_saved_for` (before the subscriber early-return) and `post_background_saved`, plus open landing (`land_now`/`design_opened`), receiving document_id/path/previous_path/disk or path/read_only/links/warnings; optional save-failed hook at `save_job` error branches; preview/GLB job on `Session::scratch()` worker (`also_export` pattern) calling `io::export_glb` + `thumbnail::render/png` without mutating the live session; UI mounted in existing shell/kit controls, visible signed out, sign-in gates operations only. Proposed future tests (Kind B via `Harness`/fakes): `crates/ui-egui/src/save_job.rs` hook fires once on Ok and zero on Err; `crates/ui-egui/src/file_load.rs` linked-assembly open reports links/warnings; `crates/engine/src/thumbnail.rs` or `crates/io/src/glb_tests.rs` two-part assembly produces GLB+PNG from a scratch copy with source revision/dirty/files unchanged; keep green when implemented: `save_job.rs:1084,1118,1522`, `control.rs:5289,5294,5324`, `file.rs:11716`, `design_link.rs:1015+`, `component_link.rs` update/read-left-out tests, `glb_tests.rs`, `thumbnail.rs`.
REGESSION: **NO test file — KIND docs.** Only `docs/cloud/integration.md`; verification from repo root: `git diff --name-status -M` must show `A\tdocs/cloud/integration.md` (`git status --porcelain --untracked-files=all` before staging). No existing suite runs for this docs-only diff.

ALTERNATIVES CONSIDERED
- Implement hooks in M0-03: rejected — Tier 1 docs item; spec assigns permanent boundaries to M0-04 and requires this Architect review first.
- Reuse `DocumentWatch` events (`design.saved`/`design.opened`) as the hook: rejected — subscriber-gated (`control.rs:156`) and success-only (`control.rs:151-171,2607`), so it misses failed saves, link warnings and signed-out/idle use.
- Hook inside `Session::execute`: rejected — engine has no tab/host context, and ordinary/CLI local saves must stay independent of cloud services.

RISK / BLAST RADIUS
Docs-only diff; no code, geometry, formats, saves, settings or UI change now. Must NOT change: ordinary local save/open semantics, `.sc`/JSON format, link resolution/relative paths, thumbnail/GLB output, worker threading, or add a new workspace/title-bar/toggle; Projects stays visible signed out. Proposed M0-04 hook blast radius: five save-adoption sites (`save_job.rs:332,374,539,739,1008`), open landing (`file_load.rs:2894-3185`), and `post_background_saved`; one observer prevents per-caller drift.

QUESTION FOR ARCHITECT
Should M0-04 hang cloud sync on an always-on app-level observer at the save-adoption/open-landing points (proposed), rather than on the subscriber-gated `DocumentWatch` control events?

## LESSONS PROPOSED
- `DocumentWatch` events are subscriber-gated and success-only: `post_design_saved_for` returns before posting when no control client is subscribed (`crates/ui-egui/src/control.rs:156-158`), and there is no save-failed/open-failed event; cloud sync must use an always-on app-level hook, not event listeners.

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
The runner writes .forge/items/M0-03/02-gate1.decision.md from this reply.
A preamble may come before the decision line and notes may follow it, but output the decision line EXACTLY ONCE — a second, different decision line makes the decision unparseable. If you APPROVE a plan that changes the item's scope from item.md (re-scope), the notes MUST state the amended scope in full, starting with AMENDED SCOPE:
(the decision file number must match this request: 02)
