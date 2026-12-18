//! An in-memory provider for tests of the provider-neutral interface.

use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard};

use crate::{AccountId, Capabilities, CloudError, Project, ProjectId, RevisionId, SessionState, StorageProvider};

#[derive(Default)]
struct State {
    projects: BTreeMap<ProjectId, Project>,
    files: BTreeMap<(ProjectId, RevisionId), Vec<u8>>,
}

/// A deterministic in-memory provider for tests and local interface checks.
pub struct FakeProvider {
    id: &'static str,
    signed_in: bool,
    state: Mutex<State>,
}

impl Default for FakeProvider {
    fn default() -> Self {
        Self::signed_in()
    }
}

impl FakeProvider {
    /// A signed-in fake provider with an empty project list.
    pub fn signed_in() -> Self {
        Self { id: "fake", signed_in: true, state: Mutex::new(State::default()) }
    }

    /// A signed-out fake provider, refusing every operation like a signed-out adapter.
    pub fn signed_out() -> Self {
        Self { id: "fake", signed_in: false, state: Mutex::new(State::default()) }
    }

    fn state(&self) -> MutexGuard<'_, State> {
        match self.state.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        }
    }

    /// Add a project to the signed-in fake.
    pub fn add_project(&self, id: ProjectId, name: impl Into<String>) {
        self.state().projects.insert(id.clone(), Project { id, name: name.into(), revision: None });
    }

    /// Set a project's current revision in the signed-in fake.
    pub fn set_revision(&self, id: &ProjectId, revision: Option<RevisionId>) -> Result<(), CloudError> {
        if !self.signed_in {
            return Err(CloudError::SignedOut);
        }
        let mut state = self.state();
        let project = state.projects.get_mut(id).ok_or(CloudError::NotFound)?;
        project.revision = revision;
        Ok(())
    }
}

impl StorageProvider for FakeProvider {
    fn id(&self) -> &'static str {
        self.id
    }

    fn capabilities(&self) -> Capabilities {
        Capabilities { browse: true, download: true, upload: true, revisions: true, sharing: false, resumable_upload: true }
    }

    fn session(&self) -> SessionState {
        if self.signed_in { SessionState::SignedIn(AccountId::new("fake-account")) } else { SessionState::SignedOut }
    }

    fn list_projects(&self) -> Result<Vec<Project>, CloudError> {
        if !self.signed_in {
            return Err(CloudError::SignedOut);
        }
        Ok(self.state().projects.values().cloned().collect())
    }

    fn download(&self, project: &ProjectId, revision: &RevisionId) -> Result<Vec<u8>, CloudError> {
        if !self.signed_in {
            return Err(CloudError::SignedOut);
        }
        self.state().files.get(&(project.clone(), revision.clone())).cloned().ok_or(CloudError::NotFound)
    }

    fn upload(&self, project: &ProjectId, revision: &RevisionId, bytes: &[u8]) -> Result<(), CloudError> {
        if !self.signed_in {
            return Err(CloudError::SignedOut);
        }
        let mut state = self.state();
        if !state.projects.contains_key(project) {
            return Err(CloudError::NotFound);
        }
        state.files.insert((project.clone(), revision.clone()), bytes.to_vec());
        Ok(())
    }

    fn verify(&self, project: &ProjectId, revision: &RevisionId, expected: &[u8]) -> Result<bool, CloudError> {
        if !self.signed_in {
            return Err(CloudError::SignedOut);
        }
        let state = self.state();
        Ok(state.files.get(&(project.clone(), revision.clone())).is_some_and(|bytes| bytes.as_slice() == expected))
    }
}
