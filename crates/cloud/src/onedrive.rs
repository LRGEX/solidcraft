//! The personal OneDrive provider behind [`crate::StorageProvider`].
//!
//! M0-04 wires the adapter signed out: it reports its capabilities and authentication state and
//! refuses all cloud operations with [`CloudError::SignedOut`]. No network, login, token store or
//! SDK type lives here yet; M1 implements the Graph operations behind this same interface.

use crate::{Capabilities, CloudError, Project, ProjectId, RevisionId, SessionState, StorageProvider};

/// Stable provider id.
pub const PROVIDER_ID: &str = "onedrive";

/// The personal OneDrive storage provider.
#[derive(Clone, Copy, Debug, Default)]
pub struct OneDrive;

impl OneDrive {
    /// The adapter in its permanent signed-out state.
    pub const fn signed_out() -> Self {
        Self
    }
}

impl StorageProvider for OneDrive {
    fn id(&self) -> &'static str {
        PROVIDER_ID
    }

    fn capabilities(&self) -> Capabilities {
        Capabilities {
            browse: true,
            download: true,
            upload: true,
            revisions: true,
            sharing: true,
            resumable_upload: true,
        }
    }

    fn session(&self) -> SessionState {
        SessionState::SignedOut
    }

    fn list_projects(&self) -> Result<Vec<Project>, CloudError> {
        Err(CloudError::SignedOut)
    }

    fn download(&self, _project: &ProjectId, _revision: &RevisionId) -> Result<Vec<u8>, CloudError> {
        Err(CloudError::SignedOut)
    }

    fn upload(&self, _project: &ProjectId, _revision: &RevisionId, _bytes: &[u8]) -> Result<(), CloudError> {
        Err(CloudError::SignedOut)
    }

    fn verify(&self, _project: &ProjectId, _revision: &RevisionId, _expected: &[u8]) -> Result<bool, CloudError> {
        Err(CloudError::SignedOut)
    }
}
