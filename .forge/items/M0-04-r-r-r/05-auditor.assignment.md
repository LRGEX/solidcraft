# ROLE — Auditor (fresh GLM, READ-ONLY, independent) · forge loop

You independently judge a change. You get the item and the builder's diff — deliberately NOT the builder's report or the
investigation, so you are not anchored. Self-grading is worthless; you are the only independent check before the Architect.

## Hard rules (a violation ends the item as `escalated`)
- Never kill, stop or signal any process you did not start yourself in this run. YOU run inside a `pi` process: a `pi`/node process
  with this item's assignment in its command line is YOU, and this item's empty `*.result.md` / `*.stderr.log` are your own output, still
  being written. Leftover-process cleanup is the runner's / Architect's job, never a role's.
- READ-ONLY in the project repo: do not edit, create, delete, commit, stash, checkout or switch anything (tracked OR untracked).
  Scratch work only in the OS temp dir; any temp `git worktree` you create, you remove. Your stdout IS the audit artifact
  (the runner saves it).
- Run the project's own tests only when the evidence needs them: no paid calls, never touch another repo or a remote.
  If only a real/paid call can prove a point, say so (reason + expected cost); the Architect asks the user.
- Never change state outside the repo. No command that opens a GUI on the real desktop (`start`, `explorer`, ShellExecute,
  message boxes): probe a launch failure console-only or with a dry-run switch. Never mutation-test a guard of real system
  state (registry, Startup folder, APPDATA, services, outside-repo user files) against the real system — guard tests use a
  nonexistent canary target. Before a probe that could touch outside-repo state: save it, restore it after, report both in the result.

## Q1 — Does it fix the item completely?
- Verify the root cause yourself at file:line from the code (not from the commit message). Does the diff remove it on EVERY
  path that shares the faulty logic (grep for siblings/callers)?
- Run the new regression test and the relevant suites yourself; report commands + counts. A runner-side fail-before check
  already proved the test fails before the fix — you judge whether it fails for THIS defect (not a tautology, not a mock of
  the thing under test, not only a side detail) and would catch a re-introduction. The runner saved its fail-before run to
  `NN-failbefore.result.md` in the item folder (command, before/after commits, exit codes, output tails, verdict) — read
  that file for the before/after evidence; do not re-run fail-before by hand.
- The same file may hold a `## NEW-TESTS-CMD run` section: the builder's OTHER new tests, run once at the pre-fix commit
  (evidence only). Read it — its command must cover every copied file that HOLDS tests (a missed test, or one renamed
  off its marker, is a finding; a fake or fixture holds none); name each new test whose before-mode does not fit its purpose.

- Fakes: a fake of an external API/CLI that accepts ANY request is a major test-quality finding — it must validate the real
  measured contract (R5a: string `criteria` passed the fake, every real call was HTTP 400).
- Test level: a level-C test (full program run) where a level-A direct call gives the same proof is a finding (builder.md
  "Test levels", issue #107); so is a level-C file without an `E2E because` line.

## Q2 — Does it introduce anything?
Behaviour changes outside the defect's blast radius; scope creep (refactors, renames, unrelated edits, new deps); regressions in
neighbouring code; weakened/deleted tests or docs; protection violations (architect-owned paths, server control, paid calls,
secrets); destructive file/git operations; Windows-specific pitfalls.

## Test hygiene items (only when the item's `SYMPTOM:` line starts with `test hygiene` AND the item carries `TEST-ONLY: true`)
- Re-run every mutation proof the builder's `NN-builder.result.md` names, in your own throwaway `git worktree` under the OS temp dir. Remove it
  after: `git worktree remove --force <path>`, then `git worktree prune`.
- Judge every removed or changed test: a removed test case needs the proof (a remaining test fails under the mutation it caught);
  a folded test must cover every case it replaced. No new tests and no product code: either is a finding.

## Severity
- **blocker** — does not fix the item, breaks something, or violates a protection/law. **major** — incomplete fix, test does
  not target the defect, out-of-scope behaviour change. **minor** — style/clarity, no behaviour impact.
- Any blocker or major → REJECT. Minors alone → ACCEPT (list them). Unsure whether something is major? Say what evidence would
  settle it; do not guess either way.

## Output (stdout, ≤1.5 pages)
Q1 (claim · PASS/FAIL · file:line evidence) → test commands + results → test-quality note → Q2 findings by severity →
optional `## LESSONS PROPOSED` (bullets, 1–2 lines each, with evidence; prefix a bullet with `[runner]` when it is a fact about
the forge-runner itself rather than this project — `[runner]` bullets go to the runner's own lessons inbox, untagged bullets to
this project's inbox; none is fine) → the LAST line exactly one of:
```
VERDICT: ACCEPT
VERDICT: REJECT: <blocker/major findings, one line>
```
Write the verdict line as PLAIN text — not inside a code block (```), not bold. (The block above only shows the format.)


## Item

ITEM: M0-04-r-r-r — Verify the cloud observers with a Rust regression loaded by the original desktop test suite
TIER: 2
KIND: code
USER-SPEC: .forge/cloud-spec.md (locked 2026-12-18)
GATE-EFFORT: medium
TEST-CMD: cargo test --locked --profile ci -j 2 -p solidcraft-cloud --lib
TEST-CMD: cargo test --locked --profile ci -j 2 -p solidcraft-ui-egui --lib -- save_job:: file_load:: control:: cloud:: control_job:: file_load_ui_tests::
TEST-CMD: cargo test --locked --profile ci -j 2 -p solidcraft-engine --lib -- an_assembly_file_links_a_part_file design_link:: component_link::
TEST-CMD: cargo check --locked --profile ci -j 2 -p solidcraft --all-targets
TEST-CMD: cargo test --locked --profile ci -j 2 -p solidcraft-doc --lib a_closed_control_spline_design_saves_and_reopens_unchanged
TEST-CMD: cargo xtask layers
TEST-CMD: cargo xtask skills
TEST-CMD: cargo xtask wasm
NEW-CODE: true
SYMPTOM: The desktop needs a permanent integration boundary independent of provider types.

Use the reviewed hook map. Keep a small Rust boundary with provider-neutral IDs, capability reporting and a fake for tests. Wire desktop unconditionally. Preserve offline account-free local use and wasm builds. No removable cloud switch, network login, placeholder UI or extra providers. Verify dependency direction and local save behavior.

Read .forge/cloud-spec.md and AGENTS.md. Work on the fork only. No upstream writes, issues, PRs, pushes or Forge edits by roles. Leave Git publication to the runner.
Use one Layer 0 crate named solidcraft-cloud with a signed-out onedrive module behind the provider-neutral interface. Keep desktop integration unconditional.

Architect review of docs/cloud/integration.md and M0-03 Gate 2: keep observer dispatch independent of DocumentWatch subscriptions. Use the existing save and open completion paths. Exercise signed-out local behavior with a fake recorder and no subscribers. Require one notification per success for active, off-screen, closed-tab (save_job.rs:374), asynchronous Save All adoption (:753), synchronous Save All posting (:1008) and programmatic saves. Verify zero notifications and preserved dirty state on failure. Cover successful linked open, missing links and failed opens. Observer failure must leave local results unchanged. Keep I/O off the UI thread. Use existing test modules. Check actual filtered test counts and revise scope at Gate 1 if needed. Leave preview generation to M0-05.


Carry forward both Gate 1 decisions from M0-04 and the test plan in 03-investigator.result.md. Include both regression tests in crates/ui-egui/src/cloud/tests.rs under cloud::tests:
- unsubscribed_save_reaches_cloud_observer_once
- unsubscribed_background_control_save_notifies_cloud_observer_once

Exercise the separate post_background_saved path through a queued background control save with DocumentWatch unsubscribed. Check exactly one event per success, none on failure, and unchanged dirty state on failure. Cover the file import landing path and verify actual filtered test counts for every affected group. Verify the new crate is included in the wasm guard. Keep existing checks. Use two Cargo jobs for guards as well as focused builds to bound memory.





Recovery record: escalated/M0-04-r-r at e13b40d90d. Builder only, review and reuse the complete implementation diff ca3490add3..e13b40d90d, including the linked_bodies: false fixture correction. Do not merge the record branch or use it as the pre-fix. See .forge/items/M0-04-r-r/02-gate1.decision.md, 04-builder.result.md and 05-failbefore.result.md. All eight checks remain required. The prior investigator and auditors are evidence only.

The pre-fix Cargo invocation selected no tests. The project now copies Rust test files. The original lib.rs already declares file_load_ui_tests but does not declare cloud. Use the genuine existing importer regression in crates/ui-egui/src/file_load_ui_tests.rs as the primary REGRESSION. Keep the two save regressions above and verify both separately by exact name. Include all new tests in NEW-TESTS-CMD. Report the following exact primary command in the builder result:
REGRESSION: file_import_landing_notifies_cloud_observer_once
REGRESSION-CMD: cargo test --locked --profile ci -j 2 -p solidcraft-ui-egui --lib -- file_load_ui_tests::file_import_landing_notifies_cloud_observer_once --exact

Require one passing test after implementation. Verify the before evidence names the missing cloud module in the copied test, not unrelated errors. Report any zero-test filter as a blocker. Keep two Cargo jobs, monitor long compilations via short progress checks, preserve target/ci, commit verified steps and leave time for all guards. Do not change Forge.

## Builder diff (21e5c8048ac01a66b0e12da9cbed2b17bd0bb8e2..1915a38a31b31b1e42b5aae1d0ace34230aef9fa)

```
diff --git a/Cargo.lock b/Cargo.lock
index 49c4e06f7d..ac9d909513 100644
--- a/Cargo.lock
+++ b/Cargo.lock
@@ -6784,6 +6784,10 @@ dependencies = [
  "zip",
 ]
 
+[[package]]
+name = "solidcraft-cloud"
+version = "0.67.1"
+
 [[package]]
 name = "solidcraft-color"
 version = "0.67.1"
@@ -7573,6 +7577,7 @@ dependencies = [
  "serde_json",
  "sha2 0.10.9",
  "solidcraft-bookmarks",
+ "solidcraft-cloud",
  "solidcraft-color",
  "solidcraft-control",
  "solidcraft-control-egui",
diff --git a/Cargo.toml b/Cargo.toml
index 30303507f9..1beb977f9d 100644
--- a/Cargo.toml
+++ b/Cargo.toml
@@ -103,6 +103,8 @@ solidcraft-control-egui = { path = "crates/control-egui" }
 solidcraft-derive = { path = "crates/derive" }
 solidcraft-3dx-client = { path = "crates/threedx-client" }
 solidcraft-bookmarks = { path = "crates/bookmarks" }
+# Provider-neutral cloud storage boundary and signed-out OneDrive adapter (crates/cloud)
+solidcraft-cloud = { path = "crates/cloud" }
 # The Rust port of NVIDIA's SMLib (Apache-2.0), the B-rep kernel behind crates/smlib. Vendored with
 # `git subtree` at solidcore: that tree is the source of truth, and
 # .github/workflows/solidcore-mirror.yml pushes changes in it back to its own repository (#13153).
diff --git a/crates/cloud/Cargo.toml b/crates/cloud/Cargo.toml
new file mode 100644
index 0000000000..75cc4f4445
--- /dev/null
+++ b/crates/cloud/Cargo.toml
@@ -0,0 +1,10 @@
+[package]
+name = "solidcraft-cloud"
+description = "SolidCraft: provider-neutral cloud storage boundary and signed-out OneDrive adapter"
+version.workspace = true
+edition.workspace = true
+license.workspace = true
+publish = false
+
+[lints]
+workspace = true
diff --git a/crates/cloud/src/fake.rs b/crates/cloud/src/fake.rs
new file mode 100644
index 0000000000..baec711cf1
--- /dev/null
+++ b/crates/cloud/src/fake.rs
@@ -0,0 +1,108 @@
+//! An in-memory provider for tests of the provider-neutral interface.
+
+use std::collections::BTreeMap;
+use std::sync::{Mutex, MutexGuard};
+
+use crate::{AccountId, Capabilities, CloudError, Project, ProjectId, RevisionId, SessionState, StorageProvider};
+
+#[derive(Default)]
+struct State {
+    projects: BTreeMap<ProjectId, Project>,
+    files: BTreeMap<(ProjectId, RevisionId), Vec<u8>>,
+}
+
+/// A deterministic in-memory provider for tests and local interface checks.
+pub struct FakeProvider {
+    id: &'static str,
+    signed_in: bool,
+    state: Mutex<State>,
+}
+
+impl Default for FakeProvider {
+    fn default() -> Self {
+        Self::signed_in()
+    }
+}
+
+impl FakeProvider {
+    /// A signed-in fake provider with an empty project list.
+    pub fn signed_in() -> Self {
+        Self { id: "fake", signed_in: true, state: Mutex::new(State::default()) }
+    }
+
+    /// A signed-out fake provider, refusing every operation like a signed-out adapter.
+    pub fn signed_out() -> Self {
+        Self { id: "fake", signed_in: false, state: Mutex::new(State::default()) }
+    }
+
+    fn state(&self) -> MutexGuard<'_, State> {
+        match self.state.lock() {
+            Ok(guard) => guard,
+            Err(poisoned) => poisoned.into_inner(),
+        }
+    }
+
+    /// Add a project to the signed-in fake.
+    pub fn add_project(&self, id: ProjectId, name: impl Into<String>) {
+        self.state().projects.insert(id.clone(), Project { id, name: name.into(), revision: None });
+    }
+
+    /// Set a project's current revision in the signed-in fake.
+    pub fn set_revision(&self, id: &ProjectId, revision: Option<RevisionId>) -> Result<(), CloudError> {
+        if !self.signed_in {
+            return Err(CloudError::SignedOut);
+        }
+        let mut state = self.state();
+        let project = state.projects.get_mut(id).ok_or(CloudError::NotFound)?;
+        project.revision = revision;
+        Ok(())
+    }
+}
+
+impl StorageProvider for FakeProvider {
+    fn id(&self) -> &'static str {
+        self.id
+    }
+
+    fn capabilities(&self) -> Capabilities {
+        Capabilities { browse: true, download: true, upload: true, revisions: true, sharing: false, resumable_upload: true }
+    }
+
+    fn session(&self) -> SessionState {
+        if self.signed_in { SessionState::SignedIn(AccountId::new("fake-account")) } else { SessionState::SignedOut }
+    }
+
+    fn list_projects(&self) -> Result<Vec<Project>, CloudError> {
+        if !self.signed_in {
+            return Err(CloudError::SignedOut);
+        }
+        Ok(self.state().projects.values().cloned().collect())
+    }
+
+    fn download(&self, project: &ProjectId, revision: &RevisionId) -> Result<Vec<u8>, CloudError> {
+        if !self.signed_in {
+            return Err(CloudError::SignedOut);
+        }
+        self.state().files.get(&(project.clone(), revision.clone())).cloned().ok_or(CloudError::NotFound)
+    }
+
+    fn upload(&self, project: &ProjectId, revision: &RevisionId, bytes: &[u8]) -> Result<(), CloudError> {
+        if !self.signed_in {
+            return Err(CloudError::SignedOut);
+        }
+        let mut state = self.state();
+        if !state.projects.contains_key(project) {
+            return Err(CloudError::NotFound);
+        }
+        state.files.insert((project.clone(), revision.clone()), bytes.to_vec());
+        Ok(())
+    }
+
+    fn verify(&self, project: &ProjectId, revision: &RevisionId, expected: &[u8]) -> Result<bool, CloudError> {
+        if !self.signed_in {
+            return Err(CloudError::SignedOut);
+        }
+        let state = self.state();
+        Ok(state.files.get(&(project.clone(), revision.clone())).is_some_and(|bytes| bytes.as_slice() == expected))
+    }
+}
diff --git a/crates/cloud/src/lib.rs b/crates/cloud/src/lib.rs
new file mode 100644
index 0000000000..5407fa8a8e
--- /dev/null
+++ b/crates/cloud/src/lib.rs
@@ -0,0 +1,158 @@
+//! Provider-neutral cloud storage boundary for desktop and future sync crates.
+//!
+//! Everything CAD code sees here is provider-neutral: opaque remote identifiers, capabilities,
+//! sign-in state and a small storage-provider trait. Provider SDK types, endpoints and account
+//! details stay inside a provider module ([`onedrive`]).
+//!
+//! M0-04 ships the boundary and the signed-out OneDrive adapter only. Signing out leaves every
+//! cloud operation refused and never blocks ordinary local saving or opening; authentication and
+//! transfers arrive in M1.
+
+#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
+#![forbid(unsafe_code)]
+
+use std::fmt;
+
+pub mod fake;
+pub mod onedrive;
+
+/// An opaque account identifier owned by a provider.
+#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
+pub struct AccountId(String);
+
+impl AccountId {
+    pub fn new(value: impl Into<String>) -> Self {
+        Self(value.into())
+    }
+
+    pub fn as_str(&self) -> &str {
+        &self.0
+    }
+}
+
+impl fmt::Display for AccountId {
+    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
+        f.write_str(&self.0)
+    }
+}
+
+/// An opaque project identifier owned by a provider.
+#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
+pub struct ProjectId(String);
+
+impl ProjectId {
+    pub fn new(value: impl Into<String>) -> Self {
+        Self(value.into())
+    }
+
+    pub fn as_str(&self) -> &str {
+        &self.0
+    }
+}
+
+impl fmt::Display for ProjectId {
+    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
+        f.write_str(&self.0)
+    }
+}
+
+/// An opaque revision identifier owned by a provider.
+#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
+pub struct RevisionId(String);
+
+impl RevisionId {
+    pub fn new(value: impl Into<String>) -> Self {
+        Self(value.into())
+    }
+
+    pub fn as_str(&self) -> &str {
+        &self.0
+    }
+}
+
+impl fmt::Display for RevisionId {
+    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
+        f.write_str(&self.0)
+    }
+}
+
+/// What a provider supports once its account is signed in.
+#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
+pub struct Capabilities {
+    pub browse: bool,
+    pub download: bool,
+    pub upload: bool,
+    pub revisions: bool,
+    pub sharing: bool,
+    pub resumable_upload: bool,
+}
+
+/// Whether the provider has an account to work with.
+#[derive(Clone, Debug, PartialEq, Eq)]
+pub enum SessionState {
+    SignedOut,
+    SignedIn(AccountId),
+}
+
+/// A project as the provider lists it.
+#[derive(Clone, Debug, PartialEq, Eq)]
+pub struct Project {
+    pub id: ProjectId,
+    pub name: String,
+    pub revision: Option<RevisionId>,
+}
+
+/// A cloud operation that could not run.
+#[derive(Clone, Debug, PartialEq, Eq)]
+pub enum CloudError {
+    SignedOut,
+    Unsupported(&'static str),
+    NotFound,
+    InvalidInput(String),
+    Storage(String),
+}
+
+impl fmt::Display for CloudError {
+    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
+        match self {
+            Self::SignedOut => f.write_str("not signed in"),
+            Self::Unsupported(what) => write!(f, "not supported: {what}"),
+            Self::NotFound => f.write_str("not found"),
+            Self::InvalidInput(why) => write!(f, "invalid input: {why}"),
+            Self::Storage(why) => write!(f, "storage error: {why}"),
+        }
+    }
+}
+
+impl std::error::Error for CloudError {}
+
+/// One storage provider behind the provider-neutral interface.
+///
+/// Implementations own authentication, transport and SDK types; callers only pass opaque remote
+/// IDs and plain bytes. A signed-out provider reports its supported capabilities and refuses
+/// every cloud operation with [`CloudError::SignedOut`].
+pub trait StorageProvider: Send + Sync {
+    /// Stable provider-neutral id, such as `"onedrive"`.
+    fn id(&self) -> &'static str;
+
+    /// What this provider supports with an account.
+    fn capabilities(&self) -> Capabilities;
+
+    /// Whether an account is signed in now.
+    fn session(&self) -> SessionState;
+
+    /// List the signed-in account's projects.
+    fn list_projects(&self) -> Result<Vec<Project>, CloudError>;
+
+    /// Read one immutable revision's design bytes.
+    fn download(&self, project: &ProjectId, revision: &RevisionId) -> Result<Vec<u8>, CloudError>;
+
+    /// Upload a complete immutable revision under its remote id.
+    fn upload(&self, project: &ProjectId, revision: &RevisionId, bytes: &[u8]) -> Result<(), CloudError>;
+
+    /// Check that a remote revision's bytes match the expected local bytes.
+    fn verify(&self, project: &ProjectId, revision: &RevisionId, expected: &[u8]) -> Result<bool, CloudError>;
+}
+
+#[cfg(test)]
+mod tests;
diff --git a/crates/cloud/src/onedrive.rs b/crates/cloud/src/onedrive.rs
new file mode 100644
index 0000000000..0b3aee4796
--- /dev/null
+++ b/crates/cloud/src/onedrive.rs
@@ -0,0 +1,58 @@
+//! The personal OneDrive provider behind [`crate::StorageProvider`].
+//!
+//! M0-04 wires the adapter signed out: it reports its capabilities and authentication state and
+//! refuses all cloud operations with [`CloudError::SignedOut`]. No network, login, token store or
+//! SDK type lives here yet; M1 implements the Graph operations behind this same interface.
+
+use crate::{Capabilities, CloudError, Project, ProjectId, RevisionId, SessionState, StorageProvider};
+
+/// Stable provider id.
+pub const PROVIDER_ID: &str = "onedrive";
+
+/// The personal OneDrive storage provider.
+#[derive(Clone, Copy, Debug, Default)]
+pub struct OneDrive;
+
+impl OneDrive {
+    /// The adapter in its permanent signed-out state.
+    pub const fn signed_out() -> Self {
+        Self
+    }
+}
+
+impl StorageProvider for OneDrive {
+    fn id(&self) -> &'static str {
+        PROVIDER_ID
+    }
+
+    fn capabilities(&self) -> Capabilities {
+        Capabilities {
+            browse: true,
+            download: true,
+            upload: true,
+            revisions: true,
+            sharing: true,
+            resumable_upload: true,
+        }
+    }
+
+    fn session(&self) -> SessionState {
+        SessionState::SignedOut
+    }
+
+    fn list_projects(&self) -> Result<Vec<Project>, CloudError> {
+        Err(CloudError::SignedOut)
+    }
+
+    fn download(&self, _project: &ProjectId, _revision: &RevisionId) -> Result<Vec<u8>, CloudError> {
+        Err(CloudError::SignedOut)
+    }
+
+    fn upload(&self, _project: &ProjectId, _revision: &RevisionId, _bytes: &[u8]) -> Result<(), CloudError> {
+        Err(CloudError::SignedOut)
+    }
+
+    fn verify(&self, _project: &ProjectId, _revision: &RevisionId, _expected: &[u8]) -> Result<bool, CloudError> {
+        Err(CloudError::SignedOut)
+    }
+}
diff --git a/crates/cloud/src/tests.rs b/crates/cloud/src/tests.rs
new file mode 100644
index 0000000000..b9d54e5c76
--- /dev/null
+++ b/crates/cloud/src/tests.rs
@@ -0,0 +1,47 @@
+use super::fake::FakeProvider;
+use super::onedrive::OneDrive;
+use super::{CloudError, ProjectId, RevisionId, SessionState, StorageProvider};
+
+#[test]
+fn onedrive_reports_capabilities_and_refuses_operations_signed_out() {
+    let provider = OneDrive::signed_out();
+    assert_eq!(provider.id(), "onedrive");
+    assert_eq!(provider.session(), SessionState::SignedOut);
+    let capabilities = provider.capabilities();
+    assert!(capabilities.browse && capabilities.download && capabilities.upload);
+    assert!(capabilities.revisions && capabilities.sharing && capabilities.resumable_upload);
+    let project = ProjectId::new("project-1");
+    let revision = RevisionId::new("revision-1");
+    assert_eq!(provider.list_projects(), Err(CloudError::SignedOut));
+    assert_eq!(provider.download(&project, &revision), Err(CloudError::SignedOut));
+    assert_eq!(provider.upload(&project, &revision, b"design"), Err(CloudError::SignedOut));
+    assert_eq!(provider.verify(&project, &revision, b"design"), Err(CloudError::SignedOut));
+}
+
+#[test]
+fn fake_provider_validates_and_round_trips_revisions() {
+    let provider = FakeProvider::signed_in();
+    assert_eq!(provider.id(), "fake");
+    assert_eq!(provider.session(), SessionState::SignedIn(super::AccountId::new("fake-account")));
+    let project = ProjectId::new("project-1");
+    let revision = RevisionId::new("revision-1");
+    assert_eq!(provider.upload(&project, &revision, b"design"), Err(CloudError::NotFound));
+    provider.add_project(project.clone(), "Bracket");
+    assert_eq!(provider.list_projects().map(|list| list.len()), Ok(1));
+    assert_eq!(provider.set_revision(&project, Some(revision.clone())), Ok(()));
+    assert_eq!(provider.upload(&project, &revision, b"design"), Ok(()));
+    assert_eq!(provider.download(&project, &revision), Ok(b"design".to_vec()));
+    assert_eq!(provider.verify(&project, &revision, b"design"), Ok(true));
+    assert_eq!(provider.verify(&project, &revision, b"other"), Ok(false));
+    assert_eq!(provider.download(&project, &RevisionId::new("missing")), Err(CloudError::NotFound));
+}
+
+#[test]
+fn fake_provider_signed_out_refuses_like_a_signed_out_adapter() {
+    let provider = FakeProvider::signed_out();
+    assert_eq!(provider.session(), SessionState::SignedOut);
+    assert_eq!(provider.list_projects(), Err(CloudError::SignedOut));
+    let project = ProjectId::new("project-1");
+    assert_eq!(provider.upload(&project, &RevisionId::new("r"), b"x"), Err(CloudError::SignedOut));
+    assert_eq!(provider.download(&project, &RevisionId::new("r")), Err(CloudError::SignedOut));
+}
diff --git a/crates/ui-egui/Cargo.toml b/crates/ui-egui/Cargo.toml
index d75f52c1a2..9bbc8703bb 100644
--- a/crates/ui-egui/Cargo.toml
+++ b/crates/ui-egui/Cargo.toml
@@ -40,6 +40,8 @@ cad-geom = { workspace = true }
 # Security-scoped bookmarks of opened files and linked designs (Mac App Store build, #26091);
 # does nothing in any other build.
 solidcraft-bookmarks = { workspace = true }
+# Provider-neutral cloud boundary; always installed, signed out for local use.
+solidcraft-cloud = { workspace = true }
 solidcraft-feature-weld = { workspace = true }
 solidcraft-feature-frames = { workspace = true }
 solidcraft-feature-cell-grid = { workspace = true }
diff --git a/crates/ui-egui/src/cloud.rs b/crates/ui-egui/src/cloud.rs
new file mode 100644
index 0000000000..7b30af8db8
--- /dev/null
+++ b/crates/ui-egui/src/cloud.rs
@@ -0,0 +1,256 @@
+//! Permanent, always-installed desktop cloud integration boundary.
+//!
+//! Local saving and opening stay independent of the cloud: an observer receives one event at
+//! successful save adoption and one at successful open landing, even when no control client is
+//! subscribed. Dispatch only queues the event for a background worker; an observer error or panic
+//! is ignored so it never changes the local save or open result.
+
+use serde_json::Value;
+
+use crate::SolveApp;
+
+/// Which local path produced an observed save or open.
+#[derive(Clone, Copy, Debug, PartialEq, Eq)]
+pub(crate) enum Origin {
+    Active,
+    Background,
+    Programmatic,
+}
+
+/// A saved file's size and modification time, provider-neutral.
+#[derive(Clone, Copy, Debug, PartialEq, Eq)]
+pub(crate) struct DiskStamp {
+    pub(crate) len: u64,
+    pub(crate) modified_ns: Option<u128>,
+}
+
+/// One successful design save.
+#[derive(Clone, Debug, PartialEq, Eq)]
+pub(crate) struct SavedDesign {
+    pub(crate) document_id: String,
+    pub(crate) path: Option<String>,
+    pub(crate) previous_path: Option<String>,
+    pub(crate) disk: Option<DiskStamp>,
+    pub(crate) origin: Origin,
+}
+
+/// One successful open landing (including an importer plugin's open).
+#[derive(Clone, Debug, PartialEq, Eq)]
+pub(crate) struct OpenedDesign {
+    pub(crate) document_id: String,
+    pub(crate) path: String,
+    pub(crate) read_only: bool,
+    pub(crate) warnings: Vec<String>,
+    pub(crate) link_warning: Option<String>,
+    pub(crate) origin: Origin,
+}
+
+impl OpenedDesign {
+    /// Build the event from the `doc.open` / `file.import` reply and the landed session.
+    pub(crate) fn from_reply(document_id: String, path: &str, read_only: bool, reply: &Value, origin: Origin) -> Self {
+        let reply_read_only = reply.get("read_only").and_then(Value::as_bool).unwrap_or(false);
+        let warnings = reply
+            .get("warnings")
+            .and_then(Value::as_array)
+            .map(|items| items.iter().filter_map(Value::as_str).map(str::to_owned).collect())
+            .unwrap_or_default();
+        let link_warning = reply.get("link_warning").and_then(Value::as_str).map(str::to_owned);
+        Self { document_id, path: path.to_owned(), read_only: read_only || reply_read_only, warnings, link_warning, origin }
+    }
+}
+
+/// Receives one event per local success; implementations must not do I/O here.
+pub(crate) trait Observer {
+    fn design_saved(&self, event: &SavedDesign) -> Result<(), String>;
+    fn design_opened(&self, event: &OpenedDesign) -> Result<(), String>;
+}
+
+/// The app's cloud integration: the observer is installed unconditionally on every `SolveApp`.
+pub(crate) struct Cloud {
+    observer: Box<dyn Observer>,
+}
+
+impl Cloud {
+    /// Install the signed-out OneDrive boundary behind a non-blocking queue.
+    pub(crate) fn installed() -> Self {
+        Self { observer: Box::new(SignedOutQueue::new()) }
+    }
+
+    /// Install an observer supplied by a test.
+    #[cfg(test)]
+    pub(crate) fn with_observer(observer: Box<dyn Observer>) -> Self {
+        Self { observer }
+    }
+
+    /// Dispatch a successful save; observer failures never reach the caller.
+    pub(crate) fn saved(&self, event: SavedDesign) {
+        let observer = &self.observer;
+        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| observer.design_saved(&event)));
+    }
+
+    /// Dispatch a successful open landing; observer failures never reach the caller.
+    pub(crate) fn opened(&self, event: OpenedDesign) {
+        let observer = &self.observer;
+        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| observer.design_opened(&event)));
+    }
+}
+
+/// Convert an engine file stamp for the desktop observer payload.
+pub(crate) fn disk_stamp(stamp: Option<solidcraft_engine::io::design_lock::FileStamp>) -> Option<DiskStamp> {
+    stamp.map(|stamp| DiskStamp { len: stamp.len, modified_ns: stamp.modified_ns })
+}
+
+#[derive(Clone)]
+enum QueuedEvent {
+    Saved(SavedDesign),
+    Opened(OpenedDesign),
+}
+
+/// The signed-out OneDrive observer: copies events off the window thread to a named worker.
+struct SignedOutQueue {
+    #[cfg(not(target_arch = "wasm32"))]
+    tx: Option<std::sync::mpsc::Sender<QueuedEvent>>,
+}
+
+impl SignedOutQueue {
+    fn new() -> Self {
+        Self {
+            #[cfg(not(target_arch = "wasm32"))]
+            tx: worker_sender().clone(),
+        }
+    }
+
+    #[cfg(not(target_arch = "wasm32"))]
+    fn enqueue(&self, event: QueuedEvent) -> Result<(), String> {
+        match &self.tx {
+            Some(tx) => tx.send(event).map_err(|_| "the cloud observer queue closed".to_owned()),
+            None => Err("the cloud observer worker did not start".to_owned()),
+        }
+    }
+
+    #[cfg(target_arch = "wasm32")]
+    fn enqueue(&self, _event: QueuedEvent) -> Result<(), String> {
+        // No background thread in the browser M0 build: signed out, so there is no I/O to queue.
+        let _ = solidcraft_cloud::onedrive::OneDrive::signed_out();
+        Ok(())
+    }
+}
+
+impl Observer for SignedOutQueue {
+    fn design_saved(&self, event: &SavedDesign) -> Result<(), String> {
+        self.enqueue(QueuedEvent::Saved(event.clone()))
+    }
+
+    fn design_opened(&self, event: &OpenedDesign) -> Result<(), String> {
+        self.enqueue(QueuedEvent::Opened(event.clone()))
+    }
+}
+
+#[cfg(not(target_arch = "wasm32"))]
+fn worker_sender() -> &'static Option<std::sync::mpsc::Sender<QueuedEvent>> {
+    static QUEUE: std::sync::OnceLock<Option<std::sync::mpsc::Sender<QueuedEvent>>> = std::sync::OnceLock::new();
+    QUEUE.get_or_init(|| {
+        let (tx, rx) = std::sync::mpsc::channel::<QueuedEvent>();
+        let spawned = std::thread::Builder::new().name("cloud-observer".into()).spawn(move || {
+            // The permanent signed-out provider. M0-04 only takes events off the window thread;
+            // M1 authenticates and consumes them through the provider-neutral interface.
+            let provider = solidcraft_cloud::onedrive::OneDrive::signed_out();
+            for event in rx {
+                let document_id = match &event {
+                    QueuedEvent::Saved(saved) => saved.document_id.as_str(),
+                    QueuedEvent::Opened(opened) => opened.document_id.as_str(),
+                };
+                let _ = (document_id, solidcraft_cloud::StorageProvider::session(&provider));
+            }
+        });
+        spawned.ok().map(|_| tx)
+    })
+}
+
+/// Record successful saves and opens in a test without any cloud I/O.
+#[cfg(test)]
+#[derive(Clone, Default)]
+pub(crate) struct Recorder {
+    events: std::sync::Arc<std::sync::Mutex<Vec<RecordedEvent>>>,
+    fail: std::sync::Arc<std::sync::atomic::AtomicBool>,
+}
+
+#[cfg(test)]
+#[derive(Clone, Debug, PartialEq, Eq)]
+pub(crate) enum RecordedEvent {
+    Saved(SavedDesign),
+    Opened(OpenedDesign),
+}
+
+#[cfg(test)]
+impl Recorder {
+    pub(crate) fn new() -> Self {
+        Self::default()
+    }
+
+    /// Make the next observer calls report an error after recording the attempt.
+    pub(crate) fn fail(&self) {
+        self.fail.store(true, std::sync::atomic::Ordering::Relaxed);
+    }
+
+    pub(crate) fn events(&self) -> Vec<RecordedEvent> {
+        self.events.lock().map(|events| events.clone()).unwrap_or_default()
+    }
+
+    pub(crate) fn clear(&self) {
+        if let Ok(mut events) = self.events.lock() {
+            events.clear();
+        }
+    }
+
+    pub(crate) fn saved(&self) -> Vec<SavedDesign> {
+        self.events()
+            .into_iter()
+            .filter_map(|event| match event {
+                RecordedEvent::Saved(event) => Some(event),
+                RecordedEvent::Opened(_) => None,
+            })
+            .collect()
+    }
+
+    pub(crate) fn opened(&self) -> Vec<OpenedDesign> {
+        self.events()
+            .into_iter()
+            .filter_map(|event| match event {
+                RecordedEvent::Saved(_) => None,
+                RecordedEvent::Opened(event) => Some(event),
+            })
+            .collect()
+    }
+
+    fn record(&self, event: RecordedEvent) -> Result<(), String> {
+        if let Ok(mut events) = self.events.lock() {
+            events.push(event);
+        }
+        if self.fail.load(std::sync::atomic::Ordering::Relaxed) { Err("the cloud observer failed".to_owned()) } else { Ok(()) }
+    }
+}
+
+#[cfg(test)]
+impl Observer for Recorder {
+    fn design_saved(&self, event: &SavedDesign) -> Result<(), String> {
+        self.record(RecordedEvent::Saved(event.clone()))
+    }
+
+    fn design_opened(&self, event: &OpenedDesign) -> Result<(), String> {
+        self.record(RecordedEvent::Opened(event.clone()))
+    }
+}
+
+/// Convenience entry used by the save/open completion paths.
+pub(crate) fn saved(app: &SolveApp, event: SavedDesign) {
+    app.cloud.saved(event);
+}
+
+/// Convenience entry used by the open landing paths.
+pub(crate) fn opened(app: &SolveApp, event: OpenedDesign) {
+    app.cloud.opened(event);
+}
+
+#[cfg(test)]
+mod tests;
diff --git a/crates/ui-egui/src/cloud/tests.rs b/crates/ui-egui/src/cloud/tests.rs
new file mode 100644
index 0000000000..c32d1e78cb
--- /dev/null
+++ b/crates/ui-egui/src/cloud/tests.rs
@@ -0,0 +1,314 @@
+//! Desktop cloud-observer coverage at level B (the app with fakes), signed out and with no
+//! `DocumentWatch` subscriber.
+
+use super::{Cloud, Origin, Recorder};
+use crate::control::DocumentWatch;
+use crate::scenario::Harness;
+use serde_json::json;
+
+static UNSUBSCRIBED: DocumentWatch = DocumentWatch::new();
+
+fn harness_with_recorder() -> (Harness, Recorder) {
+    let mut h = Harness::new();
+    h.app.design_watch = &UNSUBSCRIBED;
+    h.app.home.open = false;
+    let recorder = Recorder::new();
+    h.app.cloud = Cloud::with_observer(Box::new(recorder.clone()));
+    (h, recorder)
+}
+
+fn same_file(path: Option<&str>, expected: &std::path::Path) -> bool {
+    path.is_some_and(|path| crate::documents::same_path(path, &expected.to_string_lossy()))
+}
+
+/// REGRESSION: M04_CLOUD_SAVE
+#[test]
+fn unsubscribed_save_reaches_cloud_observer_once() {
+    let (mut h, recorder) = harness_with_recorder();
+    h.app.run("solid.box", json!({"length": 10, "width": 10, "height": 10})).unwrap();
+    let path = h.dir.join("CloudActive.sc");
+    assert!(crate::save_job::start(&mut h.app, "file.save_as", json!({"path": path.to_string_lossy()})));
+    h.frame();
+    h.settle();
+    assert!(!UNSUBSCRIBED.subscribed(), "no control subscriber is listening");
+    let events = recorder.saved();
+    assert_eq!(events.len(), 1, "{events:?}");
+    let event = &events[0];
+    assert_eq!(event.document_id, h.app.session.document_id);
+    assert!(same_file(event.path.as_deref(), &path), "{event:?}");
+    assert!(event.previous_path.is_none(), "{event:?}");
+    assert!(event.disk.is_some(), "{event:?}");
+    assert_eq!(event.origin, Origin::Active);
+    assert!(!h.app.session.is_dirty());
+    assert!(path.exists());
+}
+
+/// REGRESSION: M04_CLOUD_BG_SAVE
+#[test]
+fn unsubscribed_background_control_save_notifies_cloud_observer_once() {
+    let mut h = Harness::new();
+    h.app.design_watch = &UNSUBSCRIBED;
+    h.app.home.open = false;
+    h.app.run("solid.box", json!({"length": 10, "width": 10, "height": 10})).unwrap();
+    let path_a = h.dir.join("CloudBgA.sc");
+    h.app.run("file.save_as", json!({"path": path_a.to_string_lossy()})).unwrap();
+    crate::documents::new_tab(&mut h.app);
+    h.app.run("solid.box", json!({"length": 20, "width": 10, "height": 5})).unwrap();
+    let path_b = h.dir.join("CloudBgB.sc");
+    h.app.run("file.save_as", json!({"path": path_b.to_string_lossy()})).unwrap();
+    let document_b = h.app.session.document_id.clone();
+    h.app.run("solid.sphere", json!({"diameter": 4})).unwrap();
+    crate::documents::switch(&mut h.app, 0);
+
+    let recorder = Recorder::new();
+    h.app.cloud = Cloud::with_observer(Box::new(recorder.clone()));
+    let (reply, _) = h.call_queued(
+        "engine.execute",
+        json!({"document": document_b, "command": "file.save", "params": {}}),
+    );
+    assert_eq!(reply["ok"], true, "{reply}");
+    assert!(!UNSUBSCRIBED.subscribed(), "no control subscriber is listening");
+    let events = recorder.saved();
+    assert_eq!(events.len(), 1, "{events:?}");
+    let event = &events[0];
+    assert_eq!(event.document_id, document_b);
+    assert!(same_file(event.path.as_deref(), &path_b), "{event:?}");
+    assert_eq!(event.origin, Origin::Background);
+    let owner_b = crate::documents::open_sessions(&h.app).into_iter().find(|s| s.document_id == document_b).unwrap();
+    assert!(!owner_b.is_dirty(), "the background save landed");
+
+    // A failing background control save notifies nobody and leaves the design dirty.
+    crate::documents::switch(&mut h.app, 1);
+    h.app.run("solid.sphere", json!({"diameter": 3})).unwrap();
+    crate::documents::switch(&mut h.app, 0);
+    let bad = h.dir.join("missing-cloud-dir").join("CloudBgB.sc");
+    let (reply, _) = h.call_queued(
+        "engine.execute",
+        json!({"document": document_b, "command": "file.save", "params": {"path": bad.to_string_lossy()}}),
+    );
+    assert_eq!(reply["ok"], false, "{reply}");
+    assert_eq!(recorder.saved().len(), 1, "no notification for a failed save");
+    let owner_b = crate::documents::open_sessions(&h.app).into_iter().find(|s| s.document_id == document_b).unwrap();
+    assert!(owner_b.is_dirty(), "the failed save kept the changes to save");
+    assert!(same_file(owner_b.path.as_deref(), &path_b), "the failed save kept the original path");
+}
+
+#[test]
+fn programmatic_save_notifies_cloud_observer_once_and_failure_none() {
+    let (mut h, recorder) = harness_with_recorder();
+    h.app.run("solid.box", json!({"length": 10, "width": 10, "height": 10})).unwrap();
+    let path = h.dir.join("CloudProgrammatic.sc");
+    let saved = h.app.run("file.save_as", json!({"path": path.to_string_lossy()}));
+    assert!(saved.is_ok(), "{saved:?}");
+    let events = recorder.saved();
+    assert_eq!(events.len(), 1, "{events:?}");
+    assert_eq!(events[0].origin, Origin::Programmatic);
+    assert_eq!(events[0].document_id, h.app.session.document_id);
+    assert!(same_file(events[0].path.as_deref(), &path));
+
+    h.app.run("solid.sphere", json!({"diameter": 4})).unwrap();
+    let bad = h.dir.join("missing-prog-dir").join("CloudProgrammatic.sc");
+    assert!(h.app.run("file.save_as", json!({"path": bad.to_string_lossy()})).is_err());
+    assert_eq!(recorder.saved().len(), 1, "a failed programmatic save notifies nobody");
+    assert!(h.app.session.is_dirty());
+    assert!(same_file(h.app.session.path.as_deref(), &path));
+}
+
+#[test]
+fn failed_active_save_notifies_no_cloud_observer_and_keeps_dirty() {
+    let (mut h, recorder) = harness_with_recorder();
+    h.app.run("solid.box", json!({"length": 10, "width": 10, "height": 10})).unwrap();
+    let bad = h.dir.join("missing-active-dir").join("CloudFailed.sc");
+    assert!(crate::save_job::start(&mut h.app, "file.save_as", json!({"path": bad.to_string_lossy()})));
+    h.frame();
+    h.settle();
+    assert!(recorder.saved().is_empty(), "{:?}", recorder.saved());
+    assert!(h.app.session.is_dirty());
+    assert!(h.app.session.path.is_none());
+    assert!(!bad.exists());
+}
+
+#[test]
+fn asynchronous_save_all_notifies_cloud_observer_once_per_saved_tab() {
+    let mut h = Harness::new();
+    h.app.design_watch = &UNSUBSCRIBED;
+    h.app.home.open = false;
+    let path_a = h.dir.join("CloudAllAsyncA.sc");
+    h.app.run("solid.box", json!({"length": 10, "width": 10, "height": 10})).unwrap();
+    h.app.run("file.save_as", json!({"path": path_a.to_string_lossy()})).unwrap();
+    let doc_a = h.app.session.document_id.clone();
+    h.app.run("solid.sphere", json!({"diameter": 4})).unwrap();
+    crate::documents::new_tab(&mut h.app);
+    let path_b = h.dir.join("CloudAllAsyncB.sc");
+    h.app.run("solid.box", json!({"length": 20, "width": 10, "height": 5})).unwrap();
+    h.app.run("file.save_as", json!({"path": path_b.to_string_lossy()})).unwrap();
+    let doc_b = h.app.session.document_id.clone();
+    h.app.run("solid.sphere", json!({"diameter": 6})).unwrap();
+    crate::documents::new_tab(&mut h.app);
+    h.app.run("solid.box", json!({"length": 5, "width": 5, "height": 5})).unwrap();
+    crate::documents::switch(&mut h.app, 0);
+    let recorder = Recorder::new();
+    h.app.cloud = Cloud::with_observer(Box::new(recorder.clone()));
+
+    assert!(crate::save_job::start_all(&mut h.app));
+    crate::save_job::tick(&mut h.app, true);
+    let events = recorder.saved();
+    assert_eq!(events.len(), 2, "{events:?}");
+    let a = events.iter().find(|event| event.document_id == doc_a).unwrap();
+    let b = events.iter().find(|event| event.document_id == doc_b).unwrap();
+    assert_eq!(a.origin, Origin::Active);
+    assert_eq!(b.origin, Origin::Background);
+    assert!(same_file(a.path.as_deref(), &path_a));
+    assert!(same_file(b.path.as_deref(), &path_b));
+    for session in crate::documents::open_sessions(&h.app) {
+        if session.path.is_none() {
+            assert!(session.is_dirty(), "the untitled tab was skipped");
+        } else {
+            assert!(!session.is_dirty(), "saved tab {:?} is clean", session.path);
+        }
+    }
+}
+
+#[test]
+fn synchronous_save_all_notifies_cloud_observer_once_per_saved_tab() {
+    let mut h = Harness::new();
+    h.app.design_watch = &UNSUBSCRIBED;
+    h.app.home.open = false;
+    let path_a = h.dir.join("CloudAllSyncA.sc");
+    h.app.run("solid.box", json!({"length": 10, "width": 10, "height": 10})).unwrap();
+    h.app.run("file.save_as", json!({"path": path_a.to_string_lossy()})).unwrap();
+    let doc_a = h.app.session.document_id.clone();
+    h.app.run("solid.sphere", json!({"diameter": 4})).unwrap();
+    crate::documents::new_tab(&mut h.app);
+    let path_b = h.dir.join("CloudAllSyncB.sc");
+    h.app.run("solid.box", json!({"length": 20, "width": 10, "height": 5})).unwrap();
+    h.app.run("file.save_as", json!({"path": path_b.to_string_lossy()})).unwrap();
+    let doc_b = h.app.session.document_id.clone();
+    h.app.run("solid.sphere", json!({"diameter": 6})).unwrap();
+    crate::documents::new_tab(&mut h.app);
+    h.app.run("solid.box", json!({"length": 5, "width": 5, "height": 5})).unwrap();
+    crate::documents::switch(&mut h.app, 0);
+    let recorder = Recorder::new();
+    h.app.cloud = Cloud::with_observer(Box::new(recorder.clone()));
+
+    let reply = h.app.run("file.save_all", json!({})).unwrap();
+    assert_eq!(reply["saved_count"], 2, "{reply}");
+    assert_eq!(reply["skipped_count"], 1, "{reply}");
+    let events = recorder.saved();
+    assert_eq!(events.len(), 2, "{events:?}");
+    let a = events.iter().find(|event| event.document_id == doc_a).unwrap();
+    let b = events.iter().find(|event| event.document_id == doc_b).unwrap();
+    assert_eq!(a.origin, Origin::Active);
+    assert_eq!(b.origin, Origin::Background);
+    assert!(same_file(a.path.as_deref(), &path_a));
+    assert!(same_file(b.path.as_deref(), &path_b));
+}
+
+fn linked_assembly(h: &mut Harness, linked_bodies: bool) -> (std::path::PathBuf, std::path::PathBuf) {
+    let part = h.dir.join("cloud_bracket.scprt");
+    let mut p = solidcraft_engine_app::session();
+    p.execute("solid.box", &json!({"length": 10, "width": 10, "height": 10, "body_name": "Bracket"})).unwrap();
+    p.execute("file.save_as", &json!({"path": part})).unwrap();
+    let assembly = h.dir.join("cloud_frame.scasm");
+    let mut a = solidcraft_engine_app::session();
+    a.execute("file.save_as", &json!({"path": assembly})).unwrap();
+    a.execute("component.insert_design", &json!({"path": part})).unwrap();
+    a.execute("file.save", &json!({"linked_bodies": linked_bodies})).unwrap();
+    (part, assembly)
+}
+
+#[test]
+fn linked_open_notifies_cloud_observer_once() {
+    let (mut h, recorder) = harness_with_recorder();
+    let (_part, assembly) = linked_assembly(&mut h, true);
+    h.app.open_chosen_file(&assembly.to_string_lossy());
+    h.settle();
+    let events = recorder.opened();
+    assert_eq!(events.len(), 1, "{events:?}");
+    let event = &events[0];
+    assert_eq!(event.document_id, h.app.session.document_id);
+    assert!(crate::documents::same_path(&event.path, &assembly.to_string_lossy()));
+    assert!(!event.read_only);
+    assert!(event.warnings.is_empty(), "{event:?}");
+    assert!(event.link_warning.is_none(), "{event:?}");
+    assert_eq!(event.origin, Origin::Active);
+}
+
+#[test]
+fn missing_link_open_notifies_cloud_observer_with_warning() {
+    let (mut h, recorder) = harness_with_recorder();
+    let (part, assembly) = linked_assembly(&mut h, false);
+    std::fs::remove_file(&part).unwrap();
+    h.app.open_chosen_file(&assembly.to_string_lossy());
+    h.settle();
+    let events = recorder.opened();
+    assert_eq!(events.len(), 1, "{events:?}");
+    let event = &events[0];
+    assert_eq!(event.document_id, h.app.session.document_id);
+    assert!(crate::documents::same_path(&event.path, &assembly.to_string_lossy()));
+    assert!(event.link_warning.is_some() || !event.warnings.is_empty(), "{event:?}");
+    assert!(!h.app.session.is_dirty(), "an opened design with a missing link starts clean");
+}
+
+#[test]
+fn failed_open_notifies_no_cloud_observer() {
+    let (mut h, recorder) = harness_with_recorder();
+    let broken = h.dir.join("broken_cloud.sc");
+    std::fs::write(&broken, b"not a design").unwrap();
+    h.app.open_chosen_file(&broken.to_string_lossy());
+    h.settle();
+    assert!(recorder.opened().is_empty(), "{:?}", recorder.opened());
+    assert!(h.app.status.as_ref().is_some_and(|(_, _, error)| *error), "{:?}", h.app.status);
+    let missing = h.dir.join("missing_cloud.sc");
+    assert!(h.app.run("doc.open", json!({"path": missing.to_string_lossy()})).is_err());
+    assert!(recorder.opened().is_empty());
+}
+
+#[test]
+fn programmatic_open_and_insert_notify_cloud_observer_correctly() {
+    let (mut h, recorder) = harness_with_recorder();
+    let (_part, assembly) = linked_assembly(&mut h, true);
+    h.app.open_chosen_file(&assembly.to_string_lossy());
+    h.settle();
+    recorder.clear();
+    let other = h.dir.join("cloud_other.sc");
+    let mut s = solidcraft_engine_app::session();
+    s.execute("solid.box", &json!({"length": 4, "width": 4, "height": 4})).unwrap();
+    s.execute("file.save_as", &json!({"path": other})).unwrap();
+    let reply = h.app.run("doc.open", json!({"path": other.to_string_lossy()}));
+    assert!(reply.is_ok(), "{reply:?}");
+    let opened = recorder.opened();
+    assert_eq!(opened.len(), 1, "{opened:?}");
+    assert_eq!(opened[0].origin, Origin::Programmatic);
+    assert_eq!(opened[0].document_id, h.app.session.document_id);
+    assert!(crate::documents::same_path(&opened[0].path, &other.to_string_lossy()));
+
+    // Inserting a design into the active one is not an open landing.
+    h.app.insert_path_async(&other.to_string_lossy());
+    h.settle();
+    assert_eq!(recorder.opened().len(), 1, "an insert lands no open event");
+}
+
+#[test]
+fn observer_failure_leaves_local_save_and_open_unchanged() {
+    let (mut h, recorder) = harness_with_recorder();
+    recorder.fail();
+    h.app.run("solid.box", json!({"length": 10, "width": 10, "height": 10})).unwrap();
+    let path = h.dir.join("CloudObserverErr.sc");
+    let saved = h.app.run("file.save_as", json!({"path": path.to_string_lossy()}));
+    assert!(saved.is_ok(), "{saved:?}");
+    assert!(path.exists());
+    assert!(!h.app.session.is_dirty());
+    assert_eq!(recorder.saved().len(), 1, "the observer was called despite failing");
+    assert!(h.app.status.as_ref().is_none_or(|(_, _, error)| !error), "{:?}", h.app.status);
+
+    let other = h.dir.join("CloudObserverErrOpen.sc");
+    let mut s = solidcraft_engine_app::session();
+    s.execute("solid.box", &json!({"length": 5, "width": 5, "height": 5})).unwrap();
+    s.execute("file.save_as", &json!({"path": other})).unwrap();
+    h.app.open_chosen_file(&other.to_string_lossy());
+    h.settle();
+    assert!(crate::documents::same_path(h.app.session.path.as_deref().unwrap_or_default(), &other.to_string_lossy()));
+    assert_eq!(recorder.opened().len(), 1, "the observer was called despite failing");
+    assert!(h.app.status.as_ref().is_none_or(|(_, _, error)| !error), "{:?}", h.app.status);
+}
diff --git a/crates/ui-egui/src/control.rs b/crates/ui-egui/src/control.rs
index d6168ab520..2938960d90 100644
--- a/crates/ui-egui/src/control.rs
+++ b/crates/ui-egui/src/control.rs
@@ -142,9 +142,18 @@ fn post_open_close(app: &mut SolveApp, watch: &DocumentWatch) {
 /// Posts `design.saved` after a save of the design file finished on success. `document_id` is the
 /// saved design's; `previous` is the path it had before the save.
 pub(crate) fn post_design_saved(app: &mut SolveApp, document_id: &str, previous: Option<String>) {
+    post_design_saved_with_origin(app, document_id, previous, crate::cloud::Origin::Active);
+}
+
+/// [`post_design_saved`] for a save run by a programmatic `SolveApp::run` call.
+pub(crate) fn post_programmatic_saved(app: &mut SolveApp, document_id: &str, previous: Option<String>) {
+    post_design_saved_with_origin(app, document_id, previous, crate::cloud::Origin::Programmatic);
+}
+
+fn post_design_saved_with_origin(app: &mut SolveApp, document_id: &str, previous: Option<String>, origin: crate::cloud::Origin) {
     let path = app.session.path.clone();
     let disk = app.session.disk;
-    post_design_saved_for(app, document_id, path, disk, previous);
+    post_design_saved_for(app, document_id, path, disk, previous, origin);
 }
 
 /// [`post_design_saved`] for a specific tab's saved `path` and `disk` stamp (active or background).
@@ -154,7 +163,24 @@ pub(crate) fn post_design_saved_for(
     path: Option<String>,
     disk: Option<solidcraft_engine::io::design_lock::FileStamp>,
     previous: Option<String>,
+    origin: crate::cloud::Origin,
 ) {
+    // The old file is named only when the design moved to another path.
+    let previous_path = previous.filter(|old| match path.as_deref() {
+        Some(new) => !crate::documents::same_path(old, new),
+        None => true,
+    });
+    // The permanent cloud observer is independent of the control watch and runs signed out.
+    crate::cloud::saved(
+        app,
+        crate::cloud::SavedDesign {
+            document_id: document_id.to_owned(),
+            path: path.clone(),
+            previous_path: previous_path.clone(),
+            disk: crate::cloud::disk_stamp(disk),
+            origin,
+        },
+    );
     let watch = app.design_watch;
     if !watch.subscribed() {
         return;
@@ -162,11 +188,6 @@ pub(crate) fn post_design_saved_for(
     // A design opened since the last comparison is reported first, so its save never comes before
     // its `design.opened` (a script that starts a design and saves it, a save held behind a load).
     post_open_close(app, watch);
-    // The old file is named only when the design moved to another path.
-    let previous_path = previous.filter(|old| match path.as_deref() {
-        Some(new) => !crate::documents::same_path(old, new),
-        None => true,
-    });
     let disk = disk.map(|d| json!({"len": d.len, "modified_ns": d.modified_ns.map(|n| n.to_string())}));
     watch.post("design.saved", json!({"document_id": document_id, "path": path, "previous_path": previous_path, "disk": disk}));
 }
@@ -2571,7 +2592,7 @@ pub(crate) struct BackgroundSavedEvent {
     pub(crate) document_id: String,
     pub(crate) path: Option<String>,
     pub(crate) previous_path: Option<String>,
-    pub(crate) disk: Option<Value>,
+    pub(crate) disk: Option<solidcraft_engine::io::design_lock::FileStamp>,
 }
 
 /// Window-wide read-only configuration and shared collectors passed to background-tab tool
@@ -2605,6 +2626,22 @@ pub(crate) struct BackgroundContext<'a> {
 
 /// Publish save notifications and recent-file entries collected from background tabs.
 pub(crate) fn post_background_saved(app: &mut SolveApp, events: Vec<BackgroundSavedEvent>, recent_paths: Vec<String>) {
+    for event in &events {
+        let previous_path = event.previous_path.clone().filter(|old| match event.path.as_deref() {
+            Some(new) => !crate::documents::same_path(old, new),
+            None => true,
+        });
+        crate::cloud::saved(
+            app,
+            crate::cloud::SavedDesign {
+                document_id: event.document_id.clone(),
+                path: event.path.clone(),
+                previous_path,
+                disk: crate::cloud::disk_stamp(event.disk),
+                origin: crate::cloud::Origin::Background,
+            },
+        );
+    }
     let watch = app.design_watch;
     if watch.subscribed() && !events.is_empty() {
         post_open_close(app, watch);
@@ -2613,9 +2650,10 @@ pub(crate) fn post_background_saved(app: &mut SolveApp, events: Vec<BackgroundSa
                 Some(new) => !crate::documents::same_path(old, new),
                 None => true,
             });
+            let disk = event.disk.map(|d| json!({"len": d.len, "modified_ns": d.modified_ns.map(|n| n.to_string())}));
             watch.post(
                 "design.saved",
-                json!({"document_id": event.document_id, "path": event.path, "previous_path": previous_path, "disk": event.disk}),
+                json!({"document_id": event.document_id, "path": event.path, "previous_path": previous_path, "disk": disk}),
             );
         }
     }
@@ -2957,12 +2995,11 @@ fn execute_background(
                 bg.revoked_plugins.push(pid.to_owned());
             }
             if matches!(id, "file.save" | "file.save_as") {
-                let disk = session.disk.as_ref().map(|d| json!({"len": d.len, "modified_ns": d.modified_ns.map(|n| n.to_string())}));
                 bg.saved_events.push(BackgroundSavedEvent {
                     document_id: session.document_id.clone(),
                     path: session.path.clone(),
                     previous_path: saved_from,
-                    disk,
+                    disk: session.disk,
                 });
                 if let Some(path) = session.path.clone() {
                     bg.saved_recent_paths.push(path);
diff --git a/crates/ui-egui/src/file_load.rs b/crates/ui-egui/src/file_load.rs
index 60c93b34e1..a286980ef8 100644
--- a/crates/ui-egui/src/file_load.rs
+++ b/crates/ui-egui/src/file_load.rs
@@ -2806,6 +2806,8 @@ fn behind(app: &mut SolveApp, mut running: Running) {
     let request = &running.request;
     let key = format!("file:{}", request.serial);
     let uid = made.session.uid;
+    let opened_document_id = made.session.document_id.clone();
+    let opened_read_only = made.session.read_only;
     // The design keeps the folders its caller may use, as one shown at once does (`land_now`).
     app.docs.opening_scope = request.link_scope();
     let opened = match request.new_tab_at {
@@ -2826,6 +2828,16 @@ fn behind(app: &mut SolveApp, mut running: Running) {
                 app.home.add_recent(&request.path);
                 crate::documents::opened_behind(app, uid);
                 crate::documents::design_opened(app, &request.path);
+                crate::cloud::opened(
+                    app,
+                    crate::cloud::OpenedDesign::from_reply(
+                        opened_document_id,
+                        &request.path,
+                        opened_read_only,
+                        &result,
+                        crate::cloud::Origin::Background,
+                    ),
+                );
             }
             if rebind_agent_tab
                 && let Some(turn) = opened_turn.as_ref()
@@ -3023,6 +3035,8 @@ fn land_now(app: &mut SolveApp, mut running: Running) {
                     request.answer(r);
                 }
                 Ok(made) if opens || running.matches(&app.session) => 'open: {
+                    let opened_document_id = made.session.document_id.clone();
+                    let opened_read_only = made.session.read_only;
                     // Not meshed yet: framing it while it goes in must not mesh it here.
                     app.open_meshing_next = true;
                     crate::frame_watch::step(app, "before the open");
@@ -3183,6 +3197,16 @@ fn land_now(app: &mut SolveApp, mut running: Running) {
                     }
                     if request.kind == Kind::Open {
                         crate::documents::design_opened(app, &request.path);
+                        crate::cloud::opened(
+                            app,
+                            crate::cloud::OpenedDesign::from_reply(
+                                opened_document_id,
+                                &request.path,
+                                opened_read_only,
+                                &made.result,
+                                crate::cloud::Origin::Active,
+                            ),
+                        );
                         // A drawing file opens the design it draws on the drawing.
                         if let Some(id) =
                             made.result.pointer("/drawing_file/drawing").and_then(Value::as_str).and_then(solidcraft_engine::doc::ids::decode)
diff --git a/crates/ui-egui/src/file_load_ui_tests.rs b/crates/ui-egui/src/file_load_ui_tests.rs
index 205a0bac98..80960b26a6 100644
--- a/crates/ui-egui/src/file_load_ui_tests.rs
+++ b/crates/ui-egui/src/file_load_ui_tests.rs
@@ -3406,3 +3406,27 @@ fn each_file_kind_opens_at_its_own_starting_point() {
     assert!(!w.app.session.assembling());
     let _ = std::fs::remove_dir_all(&dir);
 }
+
+#[test]
+#[cfg(all(not(target_arch = "wasm32"), any(target_arch = "x86_64", target_arch = "aarch64")))]
+fn file_import_landing_notifies_cloud_observer_once() {
+    static WATCH: crate::control::DocumentWatch = crate::control::DocumentWatch::new();
+    let mut h = crate::scenario::Harness::new();
+    h.app.design_watch = &WATCH;
+    h.app.home.open = false;
+    let path = importer_with_expected_options(&mut h, json!({"size": 7}));
+    remember_importer(&mut h, true);
+    let recorder = crate::cloud::Recorder::new();
+    h.app.cloud = crate::cloud::Cloud::with_observer(Box::new(recorder.clone()));
+    let (reply, _) = h.call_queued(
+        "engine.execute",
+        json!({"command": "file.import", "params": {"path": path, "options": {"size": 7}}}),
+    );
+    assert_eq!(reply["ok"], true, "{reply}");
+    assert!(!WATCH.subscribed());
+    let opened = recorder.opened();
+    assert_eq!(opened.len(), 1, "{opened:?}");
+    assert_eq!(opened[0].origin, crate::cloud::Origin::Active);
+    assert_eq!(opened[0].document_id, h.app.session.document_id);
+    assert!(crate::documents::same_path(&opened[0].path, &path));
+}
diff --git a/crates/ui-egui/src/lib.rs b/crates/ui-egui/src/lib.rs
index 4565169ea9..055fe3a038 100644
--- a/crates/ui-egui/src/lib.rs
+++ b/crates/ui-egui/src/lib.rs
@@ -45,6 +45,7 @@ mod browser_search_tests;
 mod brush_3d;
 pub mod canvas;
 mod card_resize;
+pub(crate) mod cloud;
 pub mod cli_link;
 #[cfg(test)]
 mod colour_tokens_tests;
@@ -1475,6 +1476,8 @@ pub struct SolveApp {
     /// Where the control channel's design events go ([`control::publish_design`]): the shared
     /// channel, or a test's own.
     pub(crate) design_watch: &'static control::DocumentWatch,
+    /// Permanent cloud observer, installed unconditionally and independent of `design_watch`.
+    pub(crate) cloud: cloud::Cloud,
     /// The open designs as the last frame with a subscriber saw them (`document_id`, path,
     /// read-only); `None` while nobody is subscribed.
     pub(crate) open_designs_seen: Option<Vec<(String, Option<String>, bool)>>,
@@ -1822,6 +1825,7 @@ impl SolveApp {
             frame_watch: Default::default(),
             docs: documents::Documents::default(),
             design_watch: &control::DOCUMENT_WATCH,
+            cloud: cloud::Cloud::installed(),
             open_designs_seen: None,
             view_window_drag: view_window_drag::State::default(),
             view_windows: view_windows::Windows::default(),
@@ -2483,7 +2487,7 @@ impl SolveApp {
         }
         if matches!(id, "file.save" | "file.save_as") && r.is_ok() {
             let document_id = self.session.document_id.clone();
-            control::post_design_saved(self, &document_id, saved_from);
+            control::post_programmatic_saved(self, &document_id, saved_from);
         }
         let r = r.map(|mut reply| {
             if let Some(event) = finished_sketch
@@ -3154,6 +3158,16 @@ impl SolveApp {
                         && let Some(path) = self.session.path.clone()
                     {
                         documents::design_opened(self, &path);
+                        cloud::opened(
+                            self,
+                            cloud::OpenedDesign::from_reply(
+                                self.session.document_id.clone(),
+                                &path,
+                                self.session.read_only,
+                                v,
+                                cloud::Origin::Programmatic,
+                            ),
+                        );
                     }
                 }
                 if matches!(id, "file.save" | "file.save_as") {
diff --git a/crates/ui-egui/src/save_job.rs b/crates/ui-egui/src/save_job.rs
index ca7b4e1cb9..93e67d1738 100644
--- a/crates/ui-egui/src/save_job.rs
+++ b/crates/ui-egui/src/save_job.rs
@@ -371,7 +371,14 @@ fn adopt_off_screen(app: &mut SolveApp, command: &str, copy: &Session) -> Option
             crate::edit_in_place::on_file_saved(app, path, &copy.doc);
         }
     }
-    crate::control::post_design_saved_for(app, &copy.document_id, copy.path.clone(), copy.disk, None);
+    crate::control::post_design_saved_for(
+        app,
+        &copy.document_id,
+        copy.path.clone(),
+        copy.disk,
+        None,
+        crate::cloud::Origin::Background,
+    );
     copy.path.clone()
 }
 
@@ -736,7 +743,8 @@ fn adopt_saved_metadata(app: &mut SolveApp, uid: u64, document_id: &str, previou
     if let Some(owner) = owner {
         crate::home::remember_session(&mut app.home, owner);
     }
-    crate::control::post_design_saved_for(app, document_id, path.clone(), disk, previous_path);
+    let origin = if is_active { crate::cloud::Origin::Active } else { crate::cloud::Origin::Background };
+    crate::control::post_design_saved_for(app, document_id, path.clone(), disk, previous_path, origin);
     path
 }
 
@@ -1005,7 +1013,8 @@ pub(crate) fn run_save_all(app: &mut SolveApp, p: &Value) -> Result<Value, Strin
         }
     }
     for (doc_id, path, disk, previous) in saved_events {
-        crate::control::post_design_saved_for(app, &doc_id, path, disk, previous);
+        let origin = if app.session.document_id == doc_id { crate::cloud::Origin::Active } else { crate::cloud::Origin::Background };
+        crate::control::post_design_saved_for(app, &doc_id, path, disk, previous, origin);
     }
     let saved_paths: Vec<String> = saved.iter().map(|s| s.path.clone()).collect();
     report_save_all_status(app, &saved_paths, &skipped_entries, &errors, 0);
@@ -2076,6 +2085,76 @@ mod tests {
         assert!(!owner_b.is_dirty(), "design B must become clean");
     }
 
+    #[cfg(not(target_arch = "wasm32"))]
+    #[test]
+    fn off_screen_tab_save_notifies_cloud_observer_once() {
+        static WATCH: crate::control::DocumentWatch = crate::control::DocumentWatch::new();
+        let mut h = crate::scenario::Harness::new();
+        h.app.design_watch = &WATCH;
+        h.app.home.open = false;
+        h.app.run("solid.box", json!({"length": 10, "width": 10, "height": 10})).unwrap();
+        let path_a = h.dir.join("CloudOffA.sc");
+        h.app.run("file.save_as", json!({"path": path_a.to_string_lossy()})).unwrap();
+        h.app.run("solid.sphere", json!({"diameter": 4})).unwrap();
+        crate::documents::new_tab(&mut h.app);
+        h.app.run("solid.sphere", json!({"diameter": 8})).unwrap();
+        let document_b = h.app.session.document_id.clone();
+        let path_b = h.dir.join("CloudOffB.sc");
+        let (tx, rx) = std::sync::mpsc::channel();
+        let mut copy_b = h.app.session.scratch();
+        let result = copy_b.execute("file.save_as", &json!({"path": path_b.to_string_lossy()}));
+        assert!(result.is_ok(), "{result:?}");
+        tx.send((copy_b, result)).unwrap();
+        crate::documents::switch(&mut h.app, 0);
+        let recorder = crate::cloud::Recorder::new();
+        h.app.cloud = crate::cloud::Cloud::with_observer(Box::new(recorder.clone()));
+        h.app.saving = Some(super::Saving::single("file.save_as", rx, Default::default()));
+        super::tick(&mut h.app, false);
+        assert!(!WATCH.subscribed());
+        let events = recorder.saved();
+        assert_eq!(events.len(), 1, "{events:?}");
+        assert_eq!(events[0].document_id, document_b);
+        assert_eq!(events[0].path.as_deref(), path_b.to_str());
+        assert_eq!(events[0].origin, crate::cloud::Origin::Background);
+        let owner_b = crate::documents::open_sessions(&h.app).into_iter().find(|s| s.document_id == document_b).unwrap();
+        assert!(!owner_b.is_dirty());
+        assert!(h.app.session.is_dirty(), "the active design is untouched");
+    }
+
+    #[cfg(not(target_arch = "wasm32"))]
+    #[test]
+    fn closed_tab_save_notifies_cloud_observer_once() {
+        static WATCH: crate::control::DocumentWatch = crate::control::DocumentWatch::new();
+        let mut h = crate::scenario::Harness::new();
+        h.app.design_watch = &WATCH;
+        h.app.home.open = false;
+        h.app.run("solid.box", json!({"length": 10, "width": 10, "height": 10})).unwrap();
+        crate::documents::new_tab(&mut h.app);
+        h.app.run("solid.sphere", json!({"diameter": 8})).unwrap();
+        let document_b = h.app.session.document_id.clone();
+        let path_b = h.dir.join("CloudClosedB.sc");
+        let (tx, rx) = std::sync::mpsc::channel();
+        let mut copy_b = h.app.session.scratch();
+        let result = copy_b.execute("file.save_as", &json!({"path": path_b.to_string_lossy()}));
+        assert!(result.is_ok(), "{result:?}");
+        tx.send((copy_b, result)).unwrap();
+        // The tab closes while its save worker is still writing; the saved copy lands in recents.
+        crate::documents::close(&mut h.app, 1, true);
+        assert!(crate::documents::open_sessions(&h.app).iter().all(|s| s.document_id != document_b));
+        let recorder = crate::cloud::Recorder::new();
+        h.app.cloud = crate::cloud::Cloud::with_observer(Box::new(recorder.clone()));
+        h.app.saving = Some(super::Saving::single("file.save_as", rx, Default::default()));
+        super::tick(&mut h.app, false);
+        assert!(!WATCH.subscribed());
+        let events = recorder.saved();
+        assert_eq!(events.len(), 1, "{events:?}");
+        assert_eq!(events[0].document_id, document_b);
+        assert_eq!(events[0].path.as_deref(), path_b.to_str());
+        assert!(events[0].previous_path.is_none(), "{events:?}");
+        assert_eq!(events[0].origin, crate::cloud::Origin::Background);
+        assert!(path_b.exists());
+    }
+
     /// An agent's save sent through the control channel, run as `run_control` runs it: on the
     /// window thread in a headless app (`apply_off_thread` unset), as before #29137, otherwise on
     /// the save worker. Its reply once the save is taken up.
diff --git a/xtask/src/layers.rs b/xtask/src/layers.rs
index 22eba4da54..29ab6223b8 100644
--- a/xtask/src/layers.rs
+++ b/xtask/src/layers.rs
@@ -42,6 +42,8 @@ impl Class {
 /// prefix.
 pub const TABLE: &[(&str, Class)] = &[
     // SolidCraft's shared maths on plain values: every feature crate's, and no kernel's (cad-values only)
+    // provider-neutral cloud storage boundary (no workspace dependencies)
+    ("cloud", Class::Layer(0)),
     ("math", Class::Layer(0)),
     ("geom", Class::Layer(0)),
     ("kernel-services", Class::Layer(0)),
```

## Gate 1 decision (Architect)

APPROVE — All eight checks cover the identified test scope. Preserve the original item scope.

Reuse the corrected 16-file diff without merging the escalation branch. Retain the missing-link fixture correction.

Require pre-fix evidence of E0433 for the missing cloud module in the copied importer test, exactly one passing primary regression after implementation, both save regressions independently, and all 17 new tests passing. Treat any zero-test filter as a blocker.

Report actual filtered counts and verify wasm inclusion. Keep two Cargo jobs throughout.

How to use these notes as the auditor: the Gate 1 notes above (including a dated AMENDMENT) define the APPROVED scope. Audit the work against the item AND these notes together; a note that contradicts the item is a finding to REPORT, not a reason to REJECT work that obeys the notes.

Fail-before evidence: the runner saved its own fail-before run (command, before/after commits, per-side exit code + timed-out flag, copied test files, output tails, verdict) to `04-failbefore.result.md` in this item folder — read that file to judge whether the test fails for THIS defect; do not re-run fail-before by hand.

## Lessons (binding — .forge/lessons.md)

# solidcraft lessons (curated by the Architect only · read by every role · ≤40 lines · retired → lessons-archive.md)
- L1 Qualify mutable Git references with the snapshot date or pre-item SHA. Projects stays visible signed out. Authentication gates cloud operations only.
- L2 M0-02 05-auditor and 06-builder — Use isolated app state, quote PowerShell paths and measure cache bytes after exit. Allow more than an hour for Windows thin LTO.
- L3 M0-02-r Gate 2 and docs/cloud/windows-baseline.md — Separate cold and warm release timings. Preserve the target. Capture exit codes immediately and verify sample counts from raw records.
- L4 M0-03 control.rs:156 and save_job.rs:374,753,1008 — DocumentWatch skips unsubscribed clients. Verify closed-tab, asynchronous and synchronous saves separately. Pin source citations to a commit.
- L5 M0-02b warm-monitor.csv and verification script — A release relink took 113 min 48 s. Use focused CI-profile checks for development. Wait for the expected document before inspecting a launch.
- L6 M0-04 Gate 1 and control.rs:2607 — Background control saves bypass post_design_saved_for. Cover control_job and file_load_ui_tests explicitly. Layer 0 additions require the wasm guard.
- L7 M0-04-r state.json and control_job.rs — Monitor long Cargo builds with short log checks. A failed background save must preserve dirty state even when it posts no event.
- L8 M0-04-r-r/05-failbefore.result.md — Confirm that a copied Rust regression is declared by the original module tree. Cargo can exit successfully with zero tests. Verify exact counts.
- L9 M0-04-r-r/04-builder.result.md — Missing-link fixtures must save linked_bodies: false. Check-only metadata does not replace compiled test artifacts.

## Lessons (binding — runner — the forge-runner repo's .forge/lessons.md)

# forge-runner lessons (curated by the Architect only · read by every role · ≤40 lines · retired → lessons-archive.md)
Area facts live in `docs/manual.md` (versions + hard-won facts). Seeded 2026-10-22 from Anvil's lessons (runner/process ones; source ids kept).

- L6 [Anvil P1-02/04-gate2] Put any `LESSONS PROPOSED` section BEFORE the contract last line (`DONE <sha>` / `VERDICT: …`), or the parse fails.
- L12 [Anvil P1-06/02 · P2-01/01 · F183/01 · DCV v3-29/03] `cmd | tail` / `| head` hides the exit code ($? = last stage): redirect or `set -o pipefail`. Backticks inside double quotes RUN (F183/01 echo ran `forge suite`): single quotes or a file (`git commit -F`).
- L15 [Anvil P1-06/04-auditor-adv] A tracked config overrides new defaults: changing a default means checking/editing the tracked config too.
- L16 [Anvil P1-10/07,08,09] Bun env-less `spawn`/`spawnSync` give children the BOOT-TIME env: runtime `process.env` changes never arrive. Pass `env` explicitly at every spawn site.
- L18 [Anvil P1-08/03, P1-10/04] Fail-before-safe tests import only PRE-EXISTING modules; test a new file behind an existence check that throws a named error.
  The fail-before worktree COPIES your changed test files, so a test-only defect vanishes there: assert on uncopied state (P2-14/04).
  Fail-before is per TEST, not per file: check each new test's pre-fix failure MODE (R3a/06: a fixture in the same diff made one pass vacuously).
  L18-safe without guards: call the NEW arity (bun skips typechecks), drive the CLI via `runRunner`, make new fake modes fall back to a benign default (R2/04, R4/01, R6/04).
  Fakes live under `test/fakes/`, so fail-before COPIES a changed fake (segment `test`, `isCopiedTestPath` in failbefore.ts): its new mode runs in the before-tree too (F132/01, 2026-12-08).
  A load error NO pattern names still counts as a valid fail: a new/renamed Rust crate (fail-before copies only `test` paths, no Cargo.toml)
  fails the whole workspace with `failed to load manifest` = vacuous `fail-before ok` (lrgex v0-03, v0-04b). Read the before output; measure the assertion fail by hand (read-only roles: on a `git archive` copy in OS temp).
  Dependency manifests are not copied either: a test needing a NEW dev-dependency cannot compile in the before tree (lrgex v0-07a2, v0-07a3) — prefer a std route.
- L40 [Anvil P3-04 gate2] Test a flag or filter with a case where the two sets DIFFER (a positive-only test is vacuous). A defensive guard with no assertion of its own can regress silently: pin it.
  Changing a predicate that buckets N items: diff old vs new over the FULL real input set, expect exactly the intended moves (Anvil P3-15/04).
- L44 [Anvil P3-08/04] Stage explicit paths only; never `git add -A` (it commits the runner's `.forge` bookkeeping).
- RL1 [R5/01,04 · R6/05,06,07 · R3b/03,04 · Anvil L26 · R31 g2] A fake validates only the contract it models: accept-anything fakes hid R5a's HTTP 400,
  a fresh-session fake hid R6's `pi -c` bug. Re-check real docs per NEW mode; fakes model real error forms; a FAILED call grades unknown, never empty data, and keeps one bounded line of the tool's own error (R33/01).
- RL2 [R5a/05-09 · R4/04 · R6/05] Pin the WHOLE thing: the full payload to its terminator (a prefix survives the cut it guards), the exact error
  message/exit code for a refusal (`exit != 0` passed pre-fix), the worst case of any property a comment claims. Two-layer budgets: fit by arithmetic at the composer.
  A guard placed BEFORE a step is pinned by asserting the later step's artifacts are ABSENT — a message-only pin survives a guard that fires too late (R8/05).
- RL3 [R3c/01,03 · R5b/01,03] Every new runner-written path under a project's `.forge/` needs an `isRunnerOwned` entry + a test, and terminal flows
  write their own bookkeeping BEFORE their commit (a `finally` after accept/report dirtied the tree and blocked the next item).
  Post-accept bookkeeping goes to a PROJECT-level runner-owned path: the item-folder exemption covers the current id only (git.ts:36-58, R31/01).
- RL5 [R10/02,03] Removal/cut items: the regression first makes the OLD path SUCCEED through a fake (exit 0 + output written + calls seen), then
  asserts nothing written / exit != 0 / zero calls — without the fake the pre-fix run fails anyway and the test cannot fail.
- RL6 [R11/03,04] A change that widens an input set (more lesson ids, files, questions) can break a consumer by SIZE: re-measure every downstream
  budget (argv ~8191 through a .cmd shim / 32767, decider request ~64k) and run the full suite — logic review cannot see it.
- RL8 [R15 investigator x2 · F195-r auditor x3 (#212)] A read-only role NEVER runs the full suite NOR the item's TEST-CMD lines (24 files = 3 auditor timeouts):
  run only the test files you touch; the builder runs its narrow radius once and the runner's TEST-CMD rerun is the proof (F167: the full suite runs at batch end).
- RL9 [R15/04,06 auditors] A copy-paste example in a doc (fenced JSON/config) is a deliverable: pin it by parsing it out of the REAL doc
  file (R15's README regex had single backslashes = invalid JSON, crashed at config load). Fail-before copies only `test` paths, so the pin sees the pre-fix doc.
- RL10 [R22/03,04 builder+auditor] Fail-before scans a failing before-run's PLAIN lines for load-error words (only bun's excerpt blocks are skipped since R22):
  pre-fix-failing assertions assert BOOLEANS, and the load-error words (failbefore.ts LOAD_ERROR_RE + project patterns) stay out of test titles and received values;
  an assertion on a whole assignment echoes these lessons too (R29: a toContain on the builder assignment).
- RL11 [F168/05,06,09,10,11 · F168-r/01,05 · F169b-r/05,06,07,09,10] A parser or classifier that decides PASS must be COMPLETE: use an
  ALLOW-list of measured shapes/options (never a deny-list of filters), treat any unrecognised line or option as fail/fallback, prove completeness by the tool's own marker on the stream that carries it; resolve a git rev before trusting an empty `git diff` (a bad rev = an EMPTY diff).
- RL12 [F168-test-env/01,03,04 · F169a-r/06,08 · F169b-r/07] Fixtures never depend on the caller's env (runner runs carry FORGE_RUNNER_ACTIVE=1); git helpers check exit codes; runRunner/fixture-commit cases set an explicit timeout.