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
