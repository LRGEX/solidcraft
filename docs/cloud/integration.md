# Desktop cloud integration map

Source map for M0-03 on the fork (`LRGEX/solidcraft`, `dev`), measured against
the locked specification in `.forge/cloud-spec.md` and the Gate 1 review
(2026-12-18). Line references are to the source tree at commit `c5ef14e55a`
(M0-03 start). This document records existing paths and proposals only: no
cloud hook, service, preference or UI is implemented by M0-03. Implementation
belongs to M0-04; GLB/thumbnail preview generation belongs to M0-05.

## Boundaries held by every later change

- SolidCraft branding and ordinary local behavior stay unchanged. Geometry,
  solver, native file formats and local save/open semantics are not altered.
- **Projects** stays visible signed out. Sign-in gates cloud operations only;
  no cloud operation is needed to save or open a local design.
- Use existing controls, icons, theme tokens, terminology and layout. No new
  workspace, title-bar additions, toggle or compile-out switch, no custom
  widgets replacing the kit's.
- Keep cloud services out of ordinary saves. The desktop integration point is
  an always-on app-level observer at save adoption and open landing. It must
  not depend on an agent/control client being subscribed.
- M0-04 adds the permanent desktop boundary and OneDrive behind a Rust
  interface; M0-05 generates a two-part GLB and thumbnail from a scratch copy
  without mutating sources.

## 1. Save path: success and failure

### Triggers

- Toolbar Save: `crates/ui-egui/src/toolbar.rs:1080` `save()` starts
  `save_job::start(app, "file.save", provenance_params(app))` at line 1104.
  Save As uses `crates/ui-egui/src/toolbar.rs:1113` `save_as()` and line 1199.
- Ctrl+S and Ctrl+Shift+S: `crates/ui-egui/src/toolbar.rs:3799-3800` (drawing
  context handled around line 3661), Home screen `crates/ui-egui/src/home.rs:860-864`.
- Native desktop menu: `apps/solidcraft/src/native_menu.rs:116` maps
  `FileAction::Save` to `ui.file.save`; the File menu rows live in
  `crates/ui-egui/src/toolbar.rs:765` `file_rows()` and run through
  `run_file_row()` around line 1007.
- Programmatic active-design commands: `crates/ui-egui/src/lib.rs:2342`
  `SolveApp::run()`. A successful `file.save`/`file.save_as` posts
  `control::post_design_saved()` at lines 2484-2487; post-command state is
  handled by `after_command()` at line 2516 and the save status/recents block
  around lines 3159+.
- Control/agent saves: `crates/ui-egui/src/control.rs:981` `handle()` and
  `handle_saving_off_thread()` dispatch `file.save`/`file.save_as` to
  `save_job::start_control()` (`save_job.rs:235`, called at `control.rs:994`).
  Background-tab batches run through `execute_background()`
  (`control.rs:2900-2970`) and return saved events to
  `control_job.rs:2286` `control::post_background_saved()`. Interactive
  `ui.file` opens use `ui_file()` at `control.rs:1750`.
- Save All and host saves: `toolbar.rs:1109` `save_all()` ->
  `save_job.rs:820` `start_all()`; the browser host's `persist_design` path is
  `save_job.rs:396` `start_host()` / `finish_host()`.

### Worker and adoption on the desktop

`crates/ui-egui/src/save_job.rs:154` `start()` clones the live session with
`Session::scratch()`, defaults `preview: true` (keeps warm display meshes for
file previews), and runs the save on a plain `std::thread` named `"save"`
(`save_job.rs:204`, also `:275` for host saves and `:843` for Save All) with an
`mpsc` channel and a `doc::progress::Progress` (`crates/doc/src/progress.rs:16`,
`watch` at line 177). On success the result is a `(Session, Result<Value>)`
copy; the live session is untouched until `save_job::tick()` (`save_job.rs:517`)
takes it up:

- active tab: `save_job.rs:538` `app.session.adopt_save(&copy)`, then
  `control::post_design_saved()` at line 539;
- off-screen/background tab: `adopt_off_screen()` around line 366 ->
  `adopt_saved_metadata()` (`save_job.rs:716`) -> `post_design_saved_for()` at
  line 739;
- Save All: `finish_save_all()` (`save_job.rs:743`) adopts each copy and posts
  `post_design_saved_for()` in the loop at line 1008;
- control/agent active save: `save_job.rs:332` `take_up_control()` calls
  `adopt_save()` and `post_design_saved()`;
- `also_export::after_save()` (`save_job.rs:547` and neighboring paths) runs
  STL/3MF/STEP exports after the design file is written, on a separate
  `"also-export"` thread (`crates/ui-egui/src/also_export.rs:73`), without
  affecting save success.

The browser host path (`persist_design: Some`) acknowledges its own write via
`finish_host()` (`save_job.rs:456`) and does not use the desktop adoption
posting above. On the desktop `Services::persist_design` is `None`
(`crates/ui-egui/src/lib.rs:745` struct `Services`, field at line 794;
`apps/solidcraft/src/lib.rs:1421`). Keep this distinction when placing hooks.

### Engine write and failure behavior

Registered command `file.save` (`crates/engine/src/cmd/file.rs:157`) ->
`save()` at line 4608 -> `write()` at line 3318. `write()` performs the
refusals/prechecks: VFS scope (`solidcraft_io::vfs::check`), active Form,
design name, plugin-data destination, uncaptured moves (`moved_uncaptured`),
read-only design (`file.save_as` required), and `disk_changed()` unless
`overwrite` is set. An incomplete link-graph cycle check is a **warning only**
(`check_written_component_cycles`, reply `warnings` / `link_warning`), not a
save failure. Failed checks restore linked-bodies/name choices so the live
session is unchanged.

Then `write_file()` (`file.rs:3408`) -> `write_bytes()` (`file.rs:3599`) ->
`container_bytes()` (`file.rs:4339`), which produces optional:
- saved display preview `saved_preview()` (`file.rs:4498`, warm meshes only),
- thumbnail PNG `crate::thumbnail::png(self)` (`file.rs:4357`).

The bytes are written atomically by
`solidcraft_io::safe_write::write_design_atomic()` (`crates/io/src/safe_write.rs:595`;
keeps a `.bak`), then `mark_saved()` updates the session's saved stamp/state.
`file.save` failure (refusal, I/O error, cancellation) leaves the live session
and its dirty changes as they were until adoption; a `FileChangedOnDisk` error
on the interactive Save opens the app `disk_prompt` (`save_job.rs:555`), and
other errors become the status/operation failure (`save_job.rs:558+`).

### Existing notifications are not the cloud hook

`crates/ui-egui/src/control.rs:144` `post_design_saved()` and `:151`
`post_design_saved_for()` post `design.saved` only through `DocumentWatch`
(`control.rs:171`), and `post_design_saved_for()` returns immediately when
`!watch.subscribed()` (`control.rs:156`). `control.rs:123` `post_open_close()`
posts `design.opened` / `design.closed` through the same watch, and
`post_background_saved()` (`control.rs:2607`) also posts `design.saved` only
while subscribed. There is no save-failed or open-failed event. Tests pinning
this protocol include `save_job.rs:1118` (browser failure keeps dirty state),
`save_job.rs:1522` (worker save adoption), `save_job.rs:1544` (one
`design.saved` with a subscriber), and `control.rs:5289,5294,5324`
(`design.opened`/`design.saved` ordering and `previous_path`).

## 2. Linked assembly open path

### Entry, worker and landing

- Toolbar/Home Open -> `crates/ui-egui/src/lib.rs:5367` `pick_open_file()` /
  `:5386` `open_chosen_file()` -> `:5330` `open_path_async()` ->
  `crates/ui-egui/src/file_load.rs:895` `begin()` or `:981` `begin_request()`.
  Control `ui.file` uses `begin_request()` (`control.rs:1750`).
- The load runs on a `"file-load"` worker thread
  (`file_load.rs:1697`, started by `start()` at line 1512) and can compute a
  `"file-load-picture"` thread (`file_load.rs:1665`). `compute()`
  (`file_load.rs:2181`) executes `doc.open` on a copy; `tick()`
  (`file_load.rs:2353`) takes it up.
- Landing: `land_now()` (`file_load.rs:2894`) adopts into a new tab
  (`documents::adopt()` `crates/ui-egui/src/documents.rs:2854`, `open_tab()`
  `documents.rs:2767`); background opens use `behind()` (`file_load.rs:2800`
  -> `documents::open_tab_behind()`).
- Successful `Kind::Open` landing calls
  `documents::design_opened(app, &request.path)` at `file_load.rs:3185` (also
  `file_load.rs:2828` for a background open, and `crates/ui-egui/src/lib.rs:3156`
  for programmatic `doc.open` through `SolveApp::run()`). It restores views and
  runs workspace/kind startup (`documents.rs:1750` `design_opened()`).
- After landing, `open_meshing::start()` (`file_load.rs:3104`,
  `crates/ui-egui/src/open_meshing.rs:177`) meshes the bodies on the warm
  worker; open warnings and read-only state are shown from the `doc.open`
  reply (`file_load.rs:3129-3194`, `app.say_link_open_warning()` at
  `ui-egui/src/lib.rs:5223`, `say_newer_file()` / `say_plugin_data()` /
  `say_signature()`).
- Preview read on open: `saved_picture()` (`file_load.rs:2095`) uses
  `thumbnail::render_meshes()` (`file_load.rs:2134`) for the Home/recents
  picture.

### Engine open, links and path resolution

- `doc.open` is registered at `crates/engine/src/cmd/file.rs:70`; `open()` at
  line 2437 -> `read_design()` at line 2960 ->
  `solidcraft_io::read_design_file_to_open()` (`crates/io/src/design.rs:1746`).
- Before evaluation, links are resolved against the file's original location
  by `component_link::resolve_design_links()` (`crates/engine/src/cmd/component_link.rs:251`)
  -> `design_link::located()` (`crates/engine/src/cmd/design_link.rs:207`).
  Omitted linked bodies are read by `component_link::read_left_out_bodies()`
  (`component_link.rs:913` / `:943`) for files saved without linked bodies;
  replacement saves preserve the link path wording through `stored()` (line
  100), `resolve()` (line 178), `located()` (line 207), `filed()` (line 232)
  and `rebase()` in `design_link.rs`.
- Reading a linked design or STEP file is centralized in
  `design_link::read_linked_file()` (`design_link.rs:797`): it refuses
  network/device paths judged from path text before I/O, enforces design/STEP
  type and size limits through `solidcraft_io::vfs::read_design_path()`, and
  reports `LinkProblem` / `LinkState` (`design_link.rs:704`, `:733`:
  `up_to_date`, `out_of_date`, `missing`, `unreadable`, `not_allowed`).
- `opened_design()` (`crates/engine/src/cmd/file.rs:2996`) replaces the
  session and returns the schema `OpenedDesign` (`crates/engine/src/schema/file.rs:1679`);
  read-only/warnings/link state are in the `doc.open` reply.
- Linked-design commands share this boundary:
  `component.insert_design` (`component_link.rs:88`, implementation around
  line 4572), `component.update_links` (`component_link.rs:117` command
  registration, `update_links()` at line 5509), `component.relink` (line 132,
  `relink()` at line 7132), and `component.links` (line 209). Their tests
  around `component_link.rs:9164+` and `design_link.rs:1011+` pin link states,
  relative paths and omitted-body reads.
- Failed open: `open()`/`read_design()` return an error before adoption; the
  active design is unchanged, the load operation reports failure, and no
  `design.opened` or landing hook runs.

## 3. Commands, control channel and workers

### Command choke points

- UI command entry: `crates/ui-egui/src/lib.rs:2342` `SolveApp::run()`, shared
  by menus, shortcuts, programmatic calls and control requests; every command
  finishes through `after_command()` (`lib.rs:2516`).
- Control call entry: `crates/ui-egui/src/control.rs:278` `execute()`,
  `handle()` (`control.rs:981`), `handle_saving_off_thread()` (`control.rs:989`),
  `ui_file()` (`control.rs:1750`), save offloading in
  `save_job::start_control()` (`save_job.rs:235`), and background batches in
  `control_job.rs` (thread spawn around line 787, batch adoption and
  `post_background_saved()` at line 2286).
- Engine entry: `crates/engine/src/lib.rs:5615` `Session::execute()` ->
  command registry `crates/engine/src/cmd/mod.rs` (`command_specs()` around
  line 826, `find_command()` around line 1055) with external command families
  installed by `crates/engine-app/src/lib.rs:14` `install()`; `family keys`
  are checked in `cmd/mod.rs:830-860`.
- Desktop control server: `apps/solidcraft/src/control_server.rs:158` `start()`
  listens for token-authenticated requests and dispatches to the app's control
  handler. Host services are installed in `Services`
  (`crates/ui-egui/src/lib.rs:745`); `persist_design: None` on desktop
  (`apps/solidcraft/src/lib.rs:1421`). The web host's `persist_design` path is
  represented by `save_job::start_host()`/`finish_host()` and must not be
  confused with the desktop worker.

### Worker patterns to reuse

Workers are plain `std::thread::Builder` threads with `std::sync::mpsc`
channels and explicit names; `crates/ui-egui/src/worker.rs:6` `spawn()` and
`:14` `spawn_or_run()` wrap the refusal-safe form. Progress/cancellation uses
`crates/doc/src/progress.rs:16` `Progress` (`cancel()` at line 76, `watch()`
at line 177), surfaced as operation rows through
`crates/ui-egui/src/operations.rs:567` `Outcome` and `:615` `ended()`.
Polling happens once per frame in `SolveApp::logic()`
(`crates/ui-egui/src/lib.rs:5937`, ticks around lines 5971-6000):
`save_job::tick()`, `also_export::tick()`, `file_load::tick()`,
`open_meshing::tick()`, `control_job`, and Home thumbnail workers
(`crates/ui-egui/src/home.rs:379,554,579,734`, including the
`"saved-thumbnail"` worker at line 379). Render jobs live in
`crates/render/src/job/` and are ticked through the render workspace.

## 4. Tessellation, saved preview and thumbnail

- Body display meshes are produced in `crates/doc/src/eval.rs`:
  `ModelBody::mesh()` line 795, `mesh_in_place()` line 1069,
  `cached_mesh()` line 1234. Tessellation is independent of saving and may be
  warm or lazy.
- Open meshing fills the warm cache on `open_meshing::start()`
  (`crates/ui-egui/src/open_meshing.rs:177`, worker around lines 78-99,
  `tick()` at line 247, `:96` body warm-up loop).
- Save keeps only warm display geometry: `saved_preview()` (`file.rs:4498`)
  returns display meshes from `cached_world_state()`/`body.cached_mesh()` and
  skips pending/error states; it never waits for an unevaluated mesh.
  `container_bytes()` includes `preview` at `file.rs:4355` and
  `thumbnail::png()` at `file.rs:4357`. `write_design_container_with_thumbnail()`
  is `crates/io/src/design.rs:352` (PNG handled at `io/src/design.rs:669`).
- Export path: `export_to_stamped()` (`crates/engine/src/cmd/file.rs:4934`)
  handles mesh formats and calls `export_glb()` for GLB; `mesh_data()`
  (`file.rs:4572`) converts a body's warm mesh to display data with name,
  colors and normals. `solidcraft_io::export_glb()` is
  `crates/io/src/glb.rs:320` (with mesh helpers at lines 334/346).
- Thumbnail API: `crates/engine/src/thumbnail.rs:57` `render()`, `:66`
  `render_meshes()`, `:78` `png()` (used by saves), `:141` `exported()` (used
  for mesh exports). Rendering delegates to the installed renderer or CPU:
  `crates/engine/src/capture.rs:63` `install()`, `:184` `installed()`,
  `:314` `png_transparent()`; the desktop installs its GPU renderer in
  `crates/ui-egui/src/gpu.rs:189` `install_picture_renderer()` and
  `:252` `install_capturer()`.
- Saved-file readers: `crates/io/src/design/thumbnail.rs:25`
  `read_design_thumbnail()` / `:29` `read_design_thumbnail_file()`;
  `crates/io/src/design.rs:992` `read_design_preview()`; the kernel-free
  `crates/design-preview` crate reads `cache/thumbnail.png`
  (`src/lib.rs:49` `picture()`) and `cache/preview.json` + `preview.bin`
  (`src/model.rs:53` `model()`), used by file browsers and Home
  (`crates/ui-egui/src/home.rs:181,372` `thumbnail()` / `remember_source()`).
- M0-05 preview generation should run on a scratch `Session::scratch()` copy
  (or a reader of saved-container bytes) on a named worker, calling
  `io::export_glb()` and `engine::thumbnail::render()`/`png()` without
  touching the live session, source revision, dirty flag or linked source
  files. The existing `also_export` worker and `saved_preview` warm-mesh rule
  are the closest pattern.

## 5. Existing UI controls and theme

- Home/Start page: `crates/ui-egui/src/home.rs:820` `show()`, rail at line 938,
  `start_body()` at line 992, recents at line 1070, `FileAction` dispatch at
  line 1298; shared page component `crates/ui-kit/src/start_page.rs:21`
  `Page` and `:150` `show()`.
- File menu and tabs: File menu `toolbar.rs:743` `file_menu()` / `:765`
  `file_rows()`; tab/workspace shell `crates/ui-egui/src/workspace.rs:36,51`;
  documents/tabs in `crates/ui-egui/src/documents.rs:2767` `open_tab()`.
- Browser: `crates/ui-egui/src/browser.rs:392` (browser state) and shared
  `crates/ui-kit/src/browser.rs:506,878`. Note `browser.rs:472` `cloud_panel`
  is the point-cloud editor panel (`mod point_clouds`), not cloud projects;
  reuse the folder/tree UI instead.
- Kit controls available without new widgets: `card` (`ui-kit/src/card.rs`),
  `panel` (`ui-kit/src/panel.rs`), `grid` (`ui-kit/src/grid.rs`), `search`
  (`ui-kit/src/search.rs`), `file_preview` (`ui-kit/src/file_preview.rs`),
  `part_card` (`ui-kit/src/part_card.rs`), `menu` (`ui-kit/src/menu.rs`),
  `confirm` (`ui-kit/src/confirm.rs`), `status` (`ui-kit/src/status.rs`),
  `Container`/`Surface` (`crates/ui-kit/src/container.rs:539,640`), and
  `start_page` (`crates/ui-kit/src/start_page.rs`).
- Colours and type come from `crates/theme/src/lib.rs:1051` `Tokens`; every
  label/message uses `solidcraft_ui_text::tr!` with sorted catalogs under
  `assets/locales` (see `AGENTS.md` / `.agents/skills/solidcraft-ui-text`).
  No cloud UI is added in M0-03.

## 6. Proposed minimal hooks for M0-04

Gate 1 decision: use an **always-on app-level desktop observer** at successful
save adoption and open landing; do not attach cloud sync to `DocumentWatch`
(subscriber-gated and success-only), and do not put cloud behavior in
`Session::execute` (engine sessions have no tab/host context and ordinary/CLI
saves must stay independent).

Proposed single observer (names provisional) in `crates/ui-egui`, installed
unconditionally on the desktop with no sign-in or subscription requirement:

- **Save adopted event** — called from one shared helper used by the existing
  posting paths **before** the `watch.subscribed()` early return:
  - `control::post_design_saved_for()` (`control.rs:151`) covers active UI
    saves (`post_design_saved` at `control.rs:144`), programmatic
    `SolveApp::run()` saves (`lib.rs:2484`), `save_job` active/control saves
    (`save_job.rs:332,539`), off-screen adoption (`save_job.rs:739`) and Save
    All (`save_job.rs:1008`);
  - `control::post_background_saved()` (`control.rs:2607`) covers background
    control-tab saves from `control_job.rs:2286` (also call the observer before
    its watch check; these events do not pass through `post_design_saved_for`,
    so there is no double notification).
  - Payload: `document_id`, `path`, `previous_path`, disk stamp, and source
    (active/background/programmatic) plus any safe link warning from the
    reply. The observer runs only after `adopt_save`/metadata adoption succeeds.
  - Failure paths (worker `Err`, cancellation, refused prechecks, `disk_prompt`
    at `save_job.rs:555`, Save All errors) never call this success observer.
    An optional separate save-failed observation can be added at the
    `save_job`/`finish_control` error branches if M0-04 needs status reporting;
    it is not required for the success hook.
  - Browser-host `persist_design` saves (`finish_host`) are not desktop cloud
    saves; leave them untouched unless a later item explicitly targets web.

- **Open landed event** — called once at successful open landing beside
  `documents::design_opened()` (`documents.rs:1750`), covering shown opens
  (`file_load.rs:3185`), background opens (`file_load.rs:2828`) and
  programmatic `doc.open` (`lib.rs:3156`); do not fire for inserts or failed
  loads. Payload: `document_id`, `path`, `read_only`, warnings/link states from
  the `doc.open` reply (or resolved session links), and source
  (shown/background/programmatic). Use this to queue index/metadata sync and
  choose preview work; linked-file read warnings already come from
  `design_link::read_linked_file()` / `read_left_out_bodies()`.

- **Preview/GLB request (M0-05)** — run after either event or on demand on a
  named worker using a scratch copy, following `also_export` (`also_export.rs:73`),
  with `Progress` cancellation and an `operations` row. It calls
  `io::export_glb()` and `thumbnail::render()`/`png()` (or `exported()` for
  export-specific thumbnails) and must leave the live session, source file
  revision, dirty bit and linked source files unchanged. The observer itself
  should only record work/request a channel message; no I/O on the window
  thread.

Keep ordinary local saves successful and independent of the observer: if the
observer or cloud services fail, the local save/open result and status stay as
they are.

## 7. Proposed tests for M0-04/M0-05 (not added by M0-03)

Kind B tests through the existing `crate::scenario::Harness` / session fakes
(existing tests to keep green are noted):

1. **Save observer without subscribers**
   (`crates/ui-egui/src/save_job.rs`): install a recorder observer and leave
   `DocumentWatch` unsubscribed; assert exactly one notification with the
   expected `document_id`, `path`, `previous_path`/disk for:
   active UI save (`save_job::start` + `tick`), background/off-screen save
   (`adopt_off_screen`/Save All), and programmatic `SolveApp::run("file.save", ...)`.
   Then assert zero notifications for a refused/failing save (bad directory or
   read-only/disk-changed refusal) and that the session remains dirty. Keep
   `save_job.rs:1118`, `:1522`, `:1544` green.
2. **Open landing observer** (`crates/ui-egui/src/file_load.rs`): open a
   linked two-part assembly through `begin`/`tick` (and a programmatic
   `doc.open` path if cheap); assert one landing event with path/read-only/
   link/warning data, including a missing/unreadable linked part producing the
   existing `LinkState` warning; assert zero landing events for a failed open.
   Keep `file_load.rs:5482`, `control.rs:5289,5294,5324` green.
3. **Scratch preview/GLB** (`crates/engine/src/thumbnail.rs` or
   `crates/io/src/glb_tests.rs`): build a two-part linked assembly in a temp
   directory, request the observer preview job, and assert valid GLB bytes and
   PNG thumbnail bytes/containers are produced while source files, source
   revision, dirty state and saved bytes are unchanged; existing
   `glb_tests.rs` and `thumbnail.rs` tests stay green.
4. Keep existing linked-link and save tests green:
   `crates/engine/src/cmd/file.rs:11716` (`an_assembly_file_links_a_part_file`),
   `crates/engine/src/cmd/design_link.rs:1011+`,
   `component_link.rs` update/read-left-out tests (e.g. line 9164, 11000),
   `glb_tests.rs`, `thumbnail.rs`.

No test file or code change is part of M0-03; the M0-04 reviewer confirms the
hook placement against this map before implementation.
