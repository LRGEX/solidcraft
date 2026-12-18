# Gate 1 request — item M0-02 (2026-12-18T01:29:12.497Z)

Ledger: .forge/ledger.md — read it together with this request.
Gate rules live in CLAUDE.md at the repo root.

## Input 1

### Investigator packet

ITEM / TIER
M0-02 — Build and launch the untouched Windows app and measure cold and incremental builds · Tier 1 · KIND: docs

SYMPTOM
The build/launch/memory baseline does not exist and cannot be measured while CI is active.
MEASURED: `ls docs/cloud/windows-baseline.md` → `ls: cannot access ...: No such file or directory`, exit 2.
MEASURED: `docs/cloud/fork-baseline.md:65-66` says "These are documented entry points only; this baseline was not built here. Build and launch measurements belong to M0-02 (`docs/cloud/windows-baseline.md`)."
MEASURED at investigation time (2026-12-18 ~04:27 +03:00): `cargo xtask ci` is running (`cargo.exe` PIDs 31820/39668 since 04:07:17; child `cargo check --workspace --all-targets --profile ci` PID 26504 and `cargo clippy ...` PID 29380), so measuring now would compete with CI. Another project's builder is also running (Ulanzi), adding load.
MEASURED environment: Windows 11 Pro 10.0.26300 build 26300, AMD Ryzen 9 3950X 16-Core/32 logical CPUs, 31.9 GB RAM; `rustc`/`cargo` 1.99.1 (rustup active toolchain `1.99.1-x86_64-pc-windows-msvc` from `rust-toolchain.toml`), MSVC BuildTools 18.11.2, PowerShell 7.6.11; E: free 56,989,937,664 bytes (~53 GiB, 97% used), C: free 17,036,279,808 bytes; repo `target` is 1.9G and must be left untouched. `cargo-xwin`, .NET SDK, and `wix` are not installed.

ROOT CAUSE
M0-02's deliverable was reserved by M0-01 and never produced. MEASURED: `docs/cloud/fork-baseline.md:65-66,131-132`; `docs/cloud/windows-baseline.md` absent. The Windows build source exists (`docs/building.md:28` documents `cargo xwin build ...`; `packaging/windows/package.ps1:72-89` builds `solidcraft -p solidcraft-cli --bins --target x86_64-pc-windows-msvc` with `+crt-static`), but local toolchain lacks `cargo-xwin` and .NET/WiX, while MSVC Rust is installed; use the native MSVC build equivalent for measurements. Hazard MEASURED: `tools/windows-startup-smoke.ps1:38-39` and `tools/windows-resize-smoke.ps1:120-121` run `Remove-Item -Recurse -Force` on real `%APPDATA%\SolidCraft\data`; do not run them for the baseline. Isolation hooks exist: `SOLIDCRAFT_SETTINGS_DIR` (`apps/solidcraft/src/lib.rs:1749`), `SOLIDCRAFT_RECOVERY_DIR` (`crates/engine/src/recovery.rs:32`), `SOLIDCRAFT_CRASH_DIR` (`crates/engine/src/crash.rs:194`), `SOLIDCRAFT_CONTROL_DIR` (`docs/control-protocol.md:504`), plus child `LOCALAPPDATA`. Token rules: `docs/control-protocol.md:494-532`; never log the token.

INVESTIGATOR AGREEMENT
single investigator

PLAN + TEST RADIUS
- Add only `docs/cloud/windows-baseline.md`; record date/time, pinned source SHA `ac08cb909a83e9554571e2b2eb8ff13992852aaa` (+ tree hash, clean tracked tree), builder-time hardware/toolchain/disk free bytes and preflight process list/load. Wait until no `cargo xtask ci`/competing cargo/rustc is running; never kill processes.
- Prepare a scratch source copy of the pinned commit with `git archive HEAD` outside the repo (or as Architect directs) so an incremental comment-only edit never touches repo sources; use a fresh isolated target `E:\solidcraft-m0-02-target` (never delete any cache or repo `target`).
- Cold build from the pinned tree/copy: `CARGO_TARGET_DIR=E:\solidcraft-m0-02-target CARGO_BUILD_JOBS=8 cargo build --release --locked --offline --target x86_64-pc-windows-msvc -p solidcraft` (bounded jobs; run in background with log, poll every 30–60 s). Record wall-clock, exit code, peak process-tree WorkingSet/PrivateMemory by PowerShell polling of `cargo/rustc/link/rust-lld`, target bytes, exe path/size.
- Launch verification: direct `System.Diagnostics.ProcessStartInfo` with `UseShellExecute=false`, child-only env (`SOLIDCRAFT_SETTINGS_DIR`, `SOLIDCRAFT_RECOVERY_DIR`, `SOLIDCRAFT_CRASH_DIR`, `SOLIDCRAFT_CONTROL_DIR`, scratch `LOCALAPPDATA`, `SOLIDCRAFT_WATCHDOG=0`), args `--sample --control <free port>`; read token from scratch token file/in-process token and never print it. Assert `document.list` shows Sample Plate, `file.save_as` to a temp `.sc` copy, quit cleanly, relaunch on the copy and assert `document.list` path/name and `document.inspect` bodies/features are intact; no `windows-*-smoke.ps1`.
- Incremental measurement: comment-only edit in the scratch source copy (record path/diff), rerun the same build/target; record wall-clock, peak memory, delta bytes and executable size. Write measured results in `docs/cloud/windows-baseline.md`; record missing evidence (installer/WiX not measured, `cargo-xwin` absent, any launch/window failure) as blockers. REGRESSION: NO test file — KIND docs; verification command: `git diff --name-status -M` (expected only `A	docs/cloud/windows-baseline.md`). Existing suites: none affected; no test run needed.

ALTERNATIVES CONSIDERED
- Run `tools/windows-startup-smoke.ps1` / `windows-resize-smoke.ps1` for launch checks: rejected because both delete real `%APPDATA%\SolidCraft\data` (measured `:38-39`/`:120-121`), violating isolation/no-delete rules; direct control-channel harness with isolated env is required.
- Measure `pwsh packaging/windows/package.ps1 -Arch x64`: rejected because .NET SDK/WiX are absent and installer publication is excluded; direct native MSVC app build is the item's target, with packaging limitation documented.

RISK / BLAST RADIUS
Measurements must not modify pinned sources, `Cargo.lock`, repo `target`, or any user cache; only `docs/cloud/windows-baseline.md` may change in the repo. Cargo may touch shared registry cache metadata naturally (never delete it). Do not leave app/cargo processes running, do not publish installers, do not include launch tokens or private paths in logs/doc, and report any unavailable GPU/window/WiX/network blocker instead of inventing values.

QUESTION FOR ARCHITECT
For the incremental timing, is a `git archive` scratch copy of pinned HEAD with a comment-only edit outside the repo acceptable (recommended to keep repo sources untouched), or must the incremental measurement be only a no-op rebuild in the repo?

## LESSONS PROPOSED
- Never reuse `tools/windows-startup-smoke.ps1` or `tools/windows-resize-smoke.ps1` for isolated manual launches: both delete real `%APPDATA%\SolidCraft\data` (`:38-39`, `:120-121`); use `ProcessStartInfo` with `UseShellExecute=false` and `SOLIDCRAFT_SETTINGS_DIR`/`SOLIDCRAFT_RECOVERY_DIR`/`SOLIDCRAFT_CRASH_DIR`/`SOLIDCRAFT_CONTROL_DIR` plus scratch `LOCALAPPDATA`.
- On this host `cargo-xwin`, .NET SDK and WiX are absent while Rust 1.99.1 + MSVC BuildTools 18.11.2 are installed; use native `cargo build --release --locked --offline --target x86_64-pc-windows-msvc -p solidcraft`, and always check `Get-CimInstance Win32_Process` for `cargo xtask ci`/competing builds before timing.

## Item

ITEM: M0-02 — Build and launch the untouched Windows app and measure cold and incremental builds
TIER: 1
KIND: docs
USER-SPEC: .forge/cloud-spec.md (locked 2026-12-18)
GATE-EFFORT: medium
SYMPTOM: Build cost and launch viability are unknown.

Record commands, toolchain, hardware, timings, peak memory and cache bytes in docs/cloud/windows-baseline.md. Use an isolated target and pinned source. Never delete user caches. Verify local sample open, save and reopen on a copy. Follow agent-tools and performance skills. Report blockers honestly.

Read .forge/cloud-spec.md and AGENTS.md. Work on the fork only. No upstream writes, issues, PRs, pushes or Forge edits by roles. Leave Git publication to the runner.

Measure only in the builder phase. The investigator should identify the commands and constraints without compiling. Do not start a competing build during cargo xtask ci. Check free space and process load before measurement. Use a fresh isolated target on E:, bounded jobs, and short progress checks to avoid watchdog expiry. No cache deletion, installer publication or changes to the pinned sources. Keep launch tokens out of all logs. Record missing evidence as a blocker.

---
Decision: reply with the decision line as exactly one of:
APPROVE (optionally followed by — <short note>)
REJECT: <reason>
ASK_USER: <question>
The runner writes .forge/items/M0-02/02-gate1.decision.md from this reply.
A preamble may come before the decision line and notes may follow it, but output the decision line EXACTLY ONCE — a second, different decision line makes the decision unparseable. If you APPROVE a plan that changes the item's scope from item.md (re-scope), the notes MUST state the amended scope in full, starting with AMENDED SCOPE:
(the decision file number must match this request: 02)
