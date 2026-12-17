//! Structured persistence boundaries.
#![forbid(unsafe_code)]

mod app;
mod collaboration;
#[allow(
    clippy::doc_markdown,
    clippy::missing_errors_doc,
    clippy::needless_pass_by_value,
    reason = "repository methods share the crate's typed error contract; decoding consumes SQLx rows"
)]
mod compile_queue;
mod config;
pub mod credentials;
mod database;
mod error;
#[allow(
    clippy::missing_errors_doc,
    clippy::needless_pass_by_value,
    clippy::too_many_lines,
    reason = "Front Matter mutation transactions keep authorization, version safety, and managed-file replacement auditable"
)]
mod front_matter;
#[allow(
    clippy::missing_errors_doc,
    clippy::needless_pass_by_value,
    clippy::too_many_lines,
    reason = "governed restoration keeps its authorization and append-only cutover transaction auditable"
)]
mod governance;
#[allow(
    clippy::missing_errors_doc,
    clippy::needless_pass_by_value,
    clippy::too_many_lines,
    reason = "bounded import parsing and dependency-ordered application remain auditable in one service module"
)]
mod institution;
#[allow(
    clippy::missing_errors_doc,
    clippy::too_many_lines,
    reason = "integration projections keep explicit allowlisted SQL fields at the authorization boundary"
)]
mod integration;
#[allow(
    clippy::missing_errors_doc,
    reason = "outbox methods share the module's structured MailOutboxError contract"
)]
mod mail_outbox;
#[allow(
    clippy::missing_errors_doc,
    reason = "PDF trace lookups share the typed V2 error contract"
)]
mod pdf_trace;
mod permissions;
#[allow(
    clippy::missing_errors_doc,
    clippy::needless_pass_by_value,
    clippy::too_many_lines,
    reason = "S5 review transactions keep authorization and state transitions adjacent"
)]
mod reviews;
mod settings;
#[allow(
    clippy::missing_errors_doc,
    clippy::needless_pass_by_value,
    reason = "V2 repository methods share a typed domain error and transaction inputs are values"
)]
mod v2;
#[allow(
    clippy::missing_errors_doc,
    clippy::needless_pass_by_value,
    clippy::too_many_lines,
    reason = "S4 repository methods share the typed V2 error contract and keep each scheduler transaction auditable"
)]
mod versions;
mod workspace;

pub use app::{
    AdminUserRecord, AppArtifactRecord, AppError, AppJobRecord, AppProjectRecord, AppRepository,
    AppSessionRecord, AppTemplateFileRecord, AppTemplateRecord, AppUserRecord,
    ResearchGroupMemberRecord, ResearchGroupRecord,
};
pub use collaboration::{
    AccountType, ChangeSetPublishResult, FilePolicy, GroupType, MemberDraftRecord,
    PendingChangeSummary, PrivateWorkingTree, ProjectAccess, ProjectedChangeState,
    ProjectedTeamFile, PublishResult, TeamFileRecord, TeamMemberRecord, TeamProjectRecord,
    TeamRecord,
};
pub use compile_queue::{
    CompileCacheRecordV1, CompileJobRecordV1, CompletionOutcome, EnqueueCompileJobV1,
    InfrastructureOutcome, PersistedArtifactV1, PostgresCompileQueue, QueueError, QueueLimits,
};
pub use config::DatabaseConfig;
pub use database::Database;
pub use error::PersistenceError;
pub use front_matter::{
    ApplyFrontMatterRequest, ExactStateRecord, FrontMatterPackFileRecord, FrontMatterPackRecord,
    FrontMatterRepository, FrontMatterRepositoryError, FrontMatterValueRecord,
    ManagedFrontMatterFile, ProjectDataset, ProjectMetadataInput, ProjectPublication,
    ProjectSourceSnippet,
};
pub use governance::{
    AllTeamsFilePolicies, BulkFilePolicyResult, ExactRestoreState, FilePolicyChange,
    FilePolicyExclusion, FilePolicySummary, RestorationApplied, RestorationRequest,
    TeamTemplateResolutionInput, TemplateChangeFile, TemplateChangeRequest, TemplateSeedFile,
    V2FilePolicy, V2FilePolicyRecord,
};
pub use institution::{
    AccountProvisioningResult, AppliedInstitutionImport, CredentialTeam, GeneratedCredential,
    ImportFileType, ImportJobPageFilter, ImportLimits, ImportMode, ImportedTeamPlan,
    InstitutionBatchUpload, InstitutionError, InstitutionImportBatch, InstitutionImportJob,
    InstitutionImportRow, InstitutionOperation, InstitutionPageFilter, InstitutionRepository,
    PaperTeamPage, PaperTeamPageFilter, ProgrammeTemplateDefault, TemplateResolution,
};
pub use integration::{
    INTEGRATION_SCOPES, IntegrationClient, IntegrationError, IntegrationPrincipal,
    IntegrationRepository, parse_blob_hash,
};
pub use mail_outbox::{
    ClaimedCredentialEmail, MailOutboxConfig, MailOutboxError, MailOutboxRepository,
    MailOutboxSummary, MailSecretCipher, expire_credential_email_payloads,
    recover_stale_credential_email_claims,
};
pub use pdf_trace::{PdfTraceMatch, PdfTraceRecord};
pub use permissions::{GroupRoles, OverrideEffect, Permission, PermissionResolver, ProjectRoles};
pub use reviews::{
    ReviewDraftSave, ReviewPaperSummary, ReviewPdfAnchorInput, ReviewPublication,
    ReviewSourceAnchorInput, ReviewThreadInput,
};
pub use settings::{BrandingSettings, EditorPreferences, RecoveryStatus};
pub use v2::{
    CollaborationAccess, CollaborationAccessMode, CollaborationRecovery, CollaborationUpdateInput,
    GlobalRole, GlobalRoleAssignment, PaperFile, PaperKind, PaperStatus, PaperTeam,
    PaperTeamMember, PaperTeamMemberView, PersonalPaper, StructuralOperationResult,
    TeamChatMessage, TeamChatTeam, V2Error, V2Repository, V2User, WriterPaper,
};
pub use versions::{
    V2ArtifactRecord, V2BuildRequest, V2BuildSubmission, V2BuildView, V2PaperVersion,
};
pub use workspace::{
    PostgresWorkspaceRepository, WorkspaceEventRecord, WorkspaceHeadRecord, WorkspaceSnapshotRecord,
};
