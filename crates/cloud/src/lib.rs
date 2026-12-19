//! Provider-neutral cloud storage boundary for desktop and future sync crates.
//!
//! Everything CAD code sees here is provider-neutral: opaque remote identifiers, capabilities,
//! sign-in state and a small storage-provider trait. Provider SDK types, endpoints and account
//! details stay inside a provider module ([`onedrive`]).
//!
//! M0-04 ships the boundary and the signed-out OneDrive adapter only. Signing out leaves every
//! cloud operation refused and never blocks ordinary local saving or opening; authentication and
//! transfers arrive in M1.

#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]

use std::fmt;

pub mod fake;
pub mod onedrive;

/// An opaque account identifier owned by a provider.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct AccountId(String);

impl AccountId {
    pub fn new(value: impl Into<String>) -> Self {
        Self(value.into())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for AccountId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// An opaque project identifier owned by a provider.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ProjectId(String);

impl ProjectId {
    pub fn new(value: impl Into<String>) -> Self {
        Self(value.into())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for ProjectId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// An opaque revision identifier owned by a provider.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct RevisionId(String);

impl RevisionId {
    pub fn new(value: impl Into<String>) -> Self {
        Self(value.into())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for RevisionId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// What a provider supports once its account is signed in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Capabilities {
    pub browse: bool,
    pub download: bool,
    pub upload: bool,
    pub revisions: bool,
    pub sharing: bool,
    pub resumable_upload: bool,
}

/// Whether the provider has an account to work with.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SessionState {
    SignedOut,
    SignedIn(AccountId),
}

/// A project as the provider lists it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Project {
    pub id: ProjectId,
    pub name: String,
    pub revision: Option<RevisionId>,
}

/// A cloud operation that could not run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CloudError {
    SignedOut,
    Unsupported(&'static str),
    NotFound,
    InvalidInput(String),
    Storage(String),
}

impl fmt::Display for CloudError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SignedOut => f.write_str("not signed in"),
            Self::Unsupported(what) => write!(f, "not supported: {what}"),
            Self::NotFound => f.write_str("not found"),
            Self::InvalidInput(why) => write!(f, "invalid input: {why}"),
            Self::Storage(why) => write!(f, "storage error: {why}"),
        }
    }
}

impl std::error::Error for CloudError {}

/// One storage provider behind the provider-neutral interface.
///
/// Implementations own authentication, transport and SDK types; callers only pass opaque remote
/// IDs and plain bytes. A signed-out provider reports its supported capabilities and refuses
/// every cloud operation with [`CloudError::SignedOut`].
pub trait StorageProvider: Send + Sync {
    /// Stable provider-neutral id, such as `"onedrive"`.
    fn id(&self) -> &'static str;

    /// What this provider supports with an account.
    fn capabilities(&self) -> Capabilities;

    /// Whether an account is signed in now.
    fn session(&self) -> SessionState;

    /// List the signed-in account's projects.
    fn list_projects(&self) -> Result<Vec<Project>, CloudError>;

    /// Read one immutable revision's design bytes.
    fn download(&self, project: &ProjectId, revision: &RevisionId) -> Result<Vec<u8>, CloudError>;

    /// Upload a complete immutable revision under its remote id.
    fn upload(&self, project: &ProjectId, revision: &RevisionId, bytes: &[u8]) -> Result<(), CloudError>;

    /// Check that a remote revision's bytes match the expected local bytes.
    fn verify(&self, project: &ProjectId, revision: &RevisionId, expected: &[u8]) -> Result<bool, CloudError>;
}

#[cfg(test)]
mod tests {
    use super::fake::FakeProvider;
    use super::onedrive::OneDrive;
    use super::{CloudError, ProjectId, RevisionId, SessionState, StorageProvider};

    #[test]
    fn onedrive_reports_capabilities_and_refuses_operations_signed_out() {
        let provider = OneDrive::signed_out();
        assert_eq!(provider.id(), "onedrive");
        assert_eq!(provider.session(), SessionState::SignedOut);
        let capabilities = provider.capabilities();
        assert!(capabilities.browse && capabilities.download && capabilities.upload);
        assert!(capabilities.revisions && capabilities.sharing && capabilities.resumable_upload);
        let project = ProjectId::new("project-1");
        let revision = RevisionId::new("revision-1");
        assert_eq!(provider.list_projects(), Err(CloudError::SignedOut));
        assert_eq!(provider.download(&project, &revision), Err(CloudError::SignedOut));
        assert_eq!(provider.upload(&project, &revision, b"design"), Err(CloudError::SignedOut));
        assert_eq!(provider.verify(&project, &revision, b"design"), Err(CloudError::SignedOut));
    }

    #[test]
    fn fake_provider_validates_and_round_trips_revisions() {
        let provider = FakeProvider::signed_in();
        assert_eq!(provider.id(), "fake");
        assert_eq!(provider.session(), SessionState::SignedIn(super::AccountId::new("fake-account")));
        let project = ProjectId::new("project-1");
        let revision = RevisionId::new("revision-1");
        assert_eq!(provider.upload(&project, &revision, b"design"), Err(CloudError::NotFound));
        provider.add_project(project.clone(), "Bracket");
        assert_eq!(provider.list_projects().map(|list| list.len()), Ok(1));
        assert_eq!(provider.set_revision(&project, Some(revision.clone())), Ok(()));
        assert_eq!(provider.upload(&project, &revision, b"design"), Ok(()));
        assert_eq!(provider.download(&project, &revision), Ok(b"design".to_vec()));
        assert_eq!(provider.verify(&project, &revision, b"design"), Ok(true));
        assert_eq!(provider.verify(&project, &revision, b"other"), Ok(false));
        assert_eq!(provider.download(&project, &RevisionId::new("missing")), Err(CloudError::NotFound));
    }

    #[test]
    fn fake_provider_signed_out_refuses_like_a_signed_out_adapter() {
        let provider = FakeProvider::signed_out();
        assert_eq!(provider.session(), SessionState::SignedOut);
        assert_eq!(provider.list_projects(), Err(CloudError::SignedOut));
        let project = ProjectId::new("project-1");
        assert_eq!(provider.upload(&project, &RevisionId::new("r"), b"x"), Err(CloudError::SignedOut));
        assert_eq!(provider.download(&project, &RevisionId::new("r")), Err(CloudError::SignedOut));
    }
}
