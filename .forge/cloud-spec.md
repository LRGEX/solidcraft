# SolidCraft cloud projects | Locked 2026-12-18

The user locked this revised plan and authorized Batch 1. Later product changes require explicit user approval.

## Release boundary

Keep SolidCraft branding and local behavior. Build cloud projects into every Windows desktop release. Always expose the feature using existing UI controls, icons, theme, terminology and layout. No toggle, compile-out switch, new workspace, title-bar additions or custom widgets. Only cloud operations require sign-in. Keep ordinary local saves independent of cloud services.

Ship personal OneDrive first. Rely on native provider sharing and permissions. Defer team workflows, browser viewing, Google Drive and MEGA. No collaboration service, hosting or simultaneous editing. Keep one authoritative provider per project.

## Desktop workflow

1. Open **Projects**, sign in with Microsoft and create a workspace. Browse projects by thumbnail, group, folder, recent activity or favorite. Search by name and filter by owner.
2. Select a design to orbit, pan, zoom, fit and hide individual components. Double-click **Open in CAD** to load the editable design with its linked parts. Show which revision is being previewed.
3. Press **Ctrl+S**. The local save completes immediately. A status badge progresses from **Saved locally** to **Uploading** to **Synced**. Offline users can keep editing cached designs and see pending changes after a restart.
4. Open **History** to preview an older revision. Restore creates a new revision, preserving intervening work.

## 2. Keep the fork small

| Boundary | Responsibility |
|---|---|
| Desktop integration | Register the Projects panel, open a cached design, observe successful saves and request a display mesh. Keep these edits in a documented list of upstream files. |
| Independent Rust crates | Project index, SQLite queue, revision manifests, preview conversion and provider adapters. Use background workers. Keep SDK types out of CAD code. |
| Storage provider | Authenticate, list changes, upload, resume, download, verify integrity and report capabilities. Use opaque remote IDs. |

Preserve geometry, solver, native formats and ordinary saves. Maintain a register of changes, owners, reasons, affected files, regression tests and retirement conditions. Add future providers through the same interface, with capability checks and provider-specific adaptations.

## Delivery

### M0 — Integration proof

Use the eight steps in the ledger. Verify the pinned Windows build and local workflow, measure resource use and review existing UI and command hooks before implementation. Prove permanent integration works signed out. Generate a two-part GLB and thumbnail without modifying sources. Verify local fixes survive a normal merge and recover from a deliberate conflict in isolation.

### M1 — OneDrive personal projects

- Start with a personal Microsoft account on Windows. Register a public desktop client, use the system browser with authorization code and PKCE, request the narrowest workable delegated access and store credentials in the OS vault. Verify app-folder support with real test accounts before expanding permissions.
- Use Microsoft Graph directly. Store each revision under a unique ID with native design files, relative paths for linked parts and drawings, content hashes, units, parent revision, author and timestamp. Keep previews outside the editable files. Block a complete status if dependencies are missing.
- Save a durable local snapshot before queueing upload. Use resumable transfers where appropriate, retry transient errors with backoff and respect throttling. Upload the manifest last. Track source sync and preview readiness separately. Reconcile remote changes using delta tokens where supported, with a full rescan if invalidated.
- Keep immutable revision manifests. Detect two revisions with the same parent and show **Keep both** or **Choose current**. Never silently overwrite a divergent edit. Preserve pending files after sign-out and isolate caches by account.

**Pass when** PC A saves offline, restarts and reconnects, then PC B opens the same assembly with intact references. Simulate a dropped upload, expired login, full quota and concurrent edits. No acknowledged save may disappear.

### M2 — Visual project browser and history

- Build the sidebar, grid, search and history. Reuse the desktop renderer if feasible. Generate GLB and WebP in the background, keyed by revision hash. Preserve transforms, part names and units. Mark stale previews and retry failed conversions independently.
- Lazy-load thumbnails and fetch the 3D preview on selection. Offer full CAD loading only on request. Defer precision measurement until accuracy has been tested against source geometry.

**Pass when** a user can browse 100 designs, rotate a preview, open a selected revision and restore an older one without manually exporting anything.

## Fork maintenance

Work only on LRGEX/solidcraft. Use dev for Forge development and main for stable releases. Read-only fetches from tangency-labs/solidcraft and isolated rehearsals are allowed. Never open issues or PRs, comment or push upstream.

Check upstream main and stable releases together on Sundays at 03:17 Riyadh (00:17 UTC, cron 17 0 * * 0) or on manual request. No other polling. Resolve tags to commits, record both SHAs, serialize and deduplicate. Skip unchanged inputs before building. Review diverging releases separately in the fork. Start each candidate from stable fork main and merge the exact upstream SHA normally. Preserve ancestry and local fixes. Never reset the fork or reapply duplicate patches.

### Candidate checks and promotion

1. A trusted controller creates a candidate branch and PR with upstream changes, touched integration files, active fixes and build links. Use a scoped GitHub App token for PR creation where downstream workflows must trigger. Keep write credentials out of candidate jobs.
2. Run candidate code on disposable runners with read-only permissions, no production credentials and isolated caches. Use pinned actions. Keep acceptance tests and policy checks under trusted control. Block automatic promotion for workflow, build-script, dependency, licensing, authentication, permission, migration or integration-hook changes and major version jumps.
3. Run formatting checks on fork changes, locked dependency checks, targeted upstream tests, all local regression tests and mock-provider tests. Build Windows with permanent cloud integration and verify signed-out local use. Run save, reopen, offline replay and preview smoke tests. Cache by OS, toolchain, profile and lockfile. Run real provider tests separately against disposable test accounts on trusted builds.
4. Auto-merge ordinary green PRs using a merge commit only while the tested base and candidate are current. Rerun if either changes. On conflict or failure, retain the last green main, update one tracking issue with failing logs and affected fixes, and retry after resolution. Never choose ours or theirs globally.
5. Produce a Windows .exe installer for personal installation and checksums from the accepted commit. Record fork SHA, upstream SHA, schema version and toolchain. Keep public releases and signing separate from weekly merges. Before distribution, review upstream branding and artwork terms, preserve required notices and verify installer identity.

**Recovery drill** — Retain the last working installer and back up the local index before migrations. Revert a faulty merge through a reviewed PR. If the older client cannot read the new schema, restore a compatible index or rebuild it from manifests while preserving unsynced snapshots. Reapply corrected changes explicitly after a revert.

After M0, prove one design across two PCs before expanding to linked assemblies, conflicts and the full browser. Use measured build times for CI budgets. Defer automatic geometry merges and cross-provider replication.

## Engineering references

- [SolidCraft build guide](https://github.com/tangency-labs/solidcraft/blob/main/docs/building.md) and [file handling](https://docs.solidcraft.io/guide/files.html)
- [Plugin boundaries](https://docs.solidcraft.io/dev/plugins.html) and [upstream notices](https://github.com/tangency-labs/solidcraft/blob/main/NOTICE)
- [GitHub Actions workflow events](https://docs.github.com/en/actions/reference/workflows-and-actions/events-that-trigger-workflows)
- [Microsoft Graph app folders](https://learn.microsoft.com/en-us/graph/onedrive-sharepoint-appfolder) and [upload sessions](https://learn.microsoft.com/en-us/graph/api/driveitem-createuploadsession)
