#![allow(unused)]
//! Paperclip control plane denotational design.
//!
//! This file is a semantic Rust source artifact for reverse-engineering and
//! reimplementation work. It is not intended to be executed by this repo.
//! Traits define meaning. Free functions in `composition` define wiring.

pub mod algebras {
    pub trait DeploymentAuthAlg {
        type Request;
        type Actor;
        type Mode;
        type Exposure;
        type SessionActor;
        type CompanyScope;

        /// Laws:
        /// - `local_trusted` resolves unauthenticated requests to a board actor.
        /// - `authenticated` resolves board actors from sessions and agent actors from bearer credentials.
        /// - terminated and pending-approval agents never resolve to valid agent actors.
        /// - private exposure admits only allow-listed private hostnames.
        fn resolve_actor(&self, request: Self::Request) -> Self::Actor;
        fn require_board(&self, actor: Self::Actor) -> bool;
        fn deployment_mode(&self) -> Self::Mode;
        fn deployment_exposure(&self) -> Self::Exposure;
        fn actor_session(&self, actor: Self::Actor) -> Option<Self::SessionActor>;
        fn actor_company_scope(&self, actor: Self::Actor) -> Option<Self::CompanyScope>;
    }

    pub trait CompanyCatalogAlg {
        type CompanyId;
        type Company;
        type CompanyDraft;
        type CompanyPatch;
        type CompanyStats;

        /// Laws:
        /// - every company has globally unique `issue_prefix`.
        /// - `create_company` allocates the next available prefix derived from company name when needed.
        /// - `remove_company` deletes all company-scoped records.
        fn list_companies(&self) -> Vec<Self::Company>;
        fn get_company(&self, company_id: Self::CompanyId) -> Option<Self::Company>;
        fn create_company(&self, draft: Self::CompanyDraft) -> Self::Company;
        fn update_company(
            &self,
            company_id: Self::CompanyId,
            patch: Self::CompanyPatch,
        ) -> Option<Self::Company>;
        fn archive_company(&self, company_id: Self::CompanyId) -> Option<Self::Company>;
        fn remove_company(&self, company_id: Self::CompanyId) -> Option<Self::Company>;
        fn company_stats(&self) -> Vec<Self::CompanyStats>;
    }

    pub trait MembershipAccessAlg {
        type CompanyId;
        type UserId;
        type PrincipalType;
        type PrincipalId;
        type PermissionKey;
        type Membership;
        type Grant;
        type MembershipRole;

        /// Laws:
        /// - `instance_admin` implies every company permission.
        /// - non-admin permissions require active membership in the same company.
        /// - grants are replaced as a whole per principal when permissions are set.
        fn is_instance_admin(&self, user_id: Self::UserId) -> bool;
        fn can_user(
            &self,
            company_id: Self::CompanyId,
            user_id: Self::UserId,
            permission_key: Self::PermissionKey,
        ) -> bool;
        fn has_permission(
            &self,
            company_id: Self::CompanyId,
            principal_type: Self::PrincipalType,
            principal_id: Self::PrincipalId,
            permission_key: Self::PermissionKey,
        ) -> bool;
        fn get_membership(
            &self,
            company_id: Self::CompanyId,
            principal_type: Self::PrincipalType,
            principal_id: Self::PrincipalId,
        ) -> Option<Self::Membership>;
        fn ensure_membership(
            &self,
            company_id: Self::CompanyId,
            principal_type: Self::PrincipalType,
            principal_id: Self::PrincipalId,
            membership_role: Option<Self::MembershipRole>,
            status: String,
        ) -> Self::Membership;
        fn list_members(&self, company_id: Self::CompanyId) -> Vec<Self::Membership>;
        fn set_member_permissions(
            &self,
            company_id: Self::CompanyId,
            membership_id: String,
            grants: Vec<Self::Grant>,
            granted_by_user_id: Option<Self::UserId>,
        ) -> Option<Self::Membership>;
        fn promote_instance_admin(&self, user_id: Self::UserId);
        fn demote_instance_admin(&self, user_id: Self::UserId);
        fn list_user_company_access(&self, user_id: Self::UserId) -> Vec<Self::Membership>;
        fn set_user_company_access(
            &self,
            user_id: Self::UserId,
            company_ids: Vec<Self::CompanyId>,
        ) -> Vec<Self::Membership>;
        fn set_principal_grants(
            &self,
            company_id: Self::CompanyId,
            principal_type: Self::PrincipalType,
            principal_id: Self::PrincipalId,
            grants: Vec<Self::Grant>,
            granted_by_user_id: Option<Self::UserId>,
        );
    }

    pub trait CompanyPortabilityAlg {
        type CompanyId;
        type ExportRequest;
        type ExportBundle;
        type PreviewRequest;
        type PreviewResult;
        type ImportRequest;
        type ImportResult;

        /// Laws:
        /// - export emits portable company and agent documents with secret requirements, not raw secret values.
        /// - preview is planning only and does not mutate target companies.
        /// - import respects collision strategy by creating, updating, renaming, or skipping agents.
        fn export_bundle(
            &self,
            company_id: Self::CompanyId,
            request: Self::ExportRequest,
        ) -> Self::ExportBundle;
        fn preview_import(&self, request: Self::PreviewRequest) -> Self::PreviewResult;
        fn import_bundle(
            &self,
            request: Self::ImportRequest,
            actor_user_id: Option<String>,
        ) -> Self::ImportResult;
    }

    pub trait SecretCatalogAlg {
        type CompanyId;
        type SecretId;
        type Secret;
        type SecretDraft;
        type SecretPatch;
        type SecretVersion;
        type AdapterConfig;

        /// Laws:
        /// - secret names are unique within a company.
        /// - rotation creates a new immutable version and advances `latest_version`.
        /// - persistence normalization forbids redacted placeholders and may require secret refs for sensitive env keys.
        /// - runtime resolution yields plain env values plus the set of secret-backed keys.
        fn list_secret_providers(&self) -> Vec<String>;
        fn list_secrets(&self, company_id: Self::CompanyId) -> Vec<Self::Secret>;
        fn get_secret(&self, secret_id: Self::SecretId) -> Option<Self::Secret>;
        fn get_secret_by_name(
            &self,
            company_id: Self::CompanyId,
            name: String,
        ) -> Option<Self::Secret>;
        fn create_secret(
            &self,
            company_id: Self::CompanyId,
            draft: Self::SecretDraft,
            user_id: Option<String>,
            agent_id: Option<String>,
        ) -> Self::Secret;
        fn rotate_secret(
            &self,
            secret_id: Self::SecretId,
            value: String,
            external_ref: Option<String>,
            user_id: Option<String>,
            agent_id: Option<String>,
        ) -> Option<Self::Secret>;
        fn update_secret(
            &self,
            secret_id: Self::SecretId,
            patch: Self::SecretPatch,
        ) -> Option<Self::Secret>;
        fn remove_secret(&self, secret_id: Self::SecretId) -> Option<Self::Secret>;
        fn resolve_secret_value(
            &self,
            company_id: Self::CompanyId,
            secret_id: Self::SecretId,
            version: Self::SecretVersion,
        ) -> Option<String>;
        fn normalize_adapter_config_for_persistence(
            &self,
            company_id: Self::CompanyId,
            config: Self::AdapterConfig,
            strict_mode: bool,
        ) -> Self::AdapterConfig;
        fn normalize_hire_payload_for_persistence(
            &self,
            company_id: Self::CompanyId,
            payload: Self::AdapterConfig,
            strict_mode: bool,
        ) -> Self::AdapterConfig;
        fn resolve_adapter_config_for_runtime(
            &self,
            company_id: Self::CompanyId,
            config: Self::AdapterConfig,
        ) -> (Self::AdapterConfig, Vec<String>);
    }

    pub trait AgentCatalogAlg {
        type CompanyId;
        type AgentId;
        type UserId;
        type Agent;
        type AgentDraft;
        type AgentPatch;
        type ApiKey;
        type ConfigRevision;
        type ReferenceResolution;

        /// Laws:
        /// - manager and report belong to the same company.
        /// - reporting relationships are acyclic.
        /// - terminated agents cannot be resumed.
        /// - pending-approval agents cannot be directly activated except through approval resolution.
        /// - normalized agent shortnames are unique within a company.
        /// - plaintext API keys are observable only at creation time.
        fn list_agents(
            &self,
            company_id: Self::CompanyId,
            include_terminated: bool,
        ) -> Vec<Self::Agent>;
        fn get_agent(&self, agent_id: Self::AgentId) -> Option<Self::Agent>;
        fn create_agent(
            &self,
            company_id: Self::CompanyId,
            draft: Self::AgentDraft,
        ) -> Self::Agent;
        fn update_agent(
            &self,
            agent_id: Self::AgentId,
            patch: Self::AgentPatch,
        ) -> Option<Self::Agent>;
        fn pause_agent(&self, agent_id: Self::AgentId) -> Option<Self::Agent>;
        fn resume_agent(&self, agent_id: Self::AgentId) -> Option<Self::Agent>;
        fn terminate_agent(&self, agent_id: Self::AgentId) -> Option<Self::Agent>;
        fn remove_agent(&self, agent_id: Self::AgentId) -> Option<Self::Agent>;
        fn activate_pending_approval_agent(
            &self,
            agent_id: Self::AgentId,
        ) -> Option<Self::Agent>;
        fn update_agent_permissions(
            &self,
            agent_id: Self::AgentId,
            can_create_agents: bool,
        ) -> Option<Self::Agent>;
        fn list_agent_config_revisions(
            &self,
            agent_id: Self::AgentId,
        ) -> Vec<Self::ConfigRevision>;
        fn get_agent_config_revision(
            &self,
            agent_id: Self::AgentId,
            revision_id: String,
        ) -> Option<Self::ConfigRevision>;
        fn rollback_agent_config_revision(
            &self,
            agent_id: Self::AgentId,
            revision_id: String,
            actor_agent_id: Option<Self::AgentId>,
            actor_user_id: Option<Self::UserId>,
        ) -> Option<Self::Agent>;
        fn create_agent_api_key(
            &self,
            agent_id: Self::AgentId,
            name: String,
        ) -> Option<Self::ApiKey>;
        fn list_agent_api_keys(&self, agent_id: Self::AgentId) -> Vec<Self::ApiKey>;
        fn revoke_agent_api_key(&self, key_id: String) -> Option<Self::ApiKey>;
        fn org_for_company(&self, company_id: Self::CompanyId) -> Vec<Self::Agent>;
        fn chain_of_command(&self, agent_id: Self::AgentId) -> Vec<Self::Agent>;
        fn running_for_agent(&self, agent_id: Self::AgentId) -> Vec<String>;
        fn resolve_agent_reference(
            &self,
            company_id: Self::CompanyId,
            reference: String,
        ) -> Self::ReferenceResolution;
    }

    pub trait AdapterCatalogAlg {
        type AdapterType;
        type AdapterModel;
        type EnvironmentContext;
        type EnvironmentResult;

        /// Laws:
        /// - adapter metadata is pure catalog state.
        /// - environment tests describe operability without mutating domain state.
        fn list_adapter_types(&self) -> Vec<Self::AdapterType>;
        fn list_adapter_models(
            &self,
            adapter_type: Self::AdapterType,
        ) -> Vec<Self::AdapterModel>;
        fn test_adapter_environment(
            &self,
            adapter_type: Self::AdapterType,
            context: Self::EnvironmentContext,
        ) -> Self::EnvironmentResult;
    }

    pub trait AdapterExecutionAlg {
        type AdapterType;
        type Agent;
        type Runtime;
        type AdapterConfig;
        type RunContext;
        type ExecutionResult;
        type SessionParams;
        type HireApprovedPayload;

        /// Laws:
        /// - adapter execution is the only boundary where Paperclip enters external runtimes.
        /// - session encoding and decoding are adapter-owned semantics.
        /// - hire-approved hooks are advisory and do not decide approval success.
        fn execute_adapter(
            &self,
            adapter_type: Self::AdapterType,
            agent: Self::Agent,
            runtime: Self::Runtime,
            config: Self::AdapterConfig,
            context: Self::RunContext,
        ) -> Self::ExecutionResult;
        fn decode_session(
            &self,
            adapter_type: Self::AdapterType,
            raw: Option<Self::SessionParams>,
        ) -> Option<Self::SessionParams>;
        fn encode_session(
            &self,
            adapter_type: Self::AdapterType,
            params: Option<Self::SessionParams>,
        ) -> Option<Self::SessionParams>;
        fn display_session(
            &self,
            adapter_type: Self::AdapterType,
            params: Option<Self::SessionParams>,
        ) -> Option<String>;
        fn supports_local_agent_jwt(&self, adapter_type: Self::AdapterType) -> bool;
        fn run_hire_approved_hook(
            &self,
            adapter_type: Self::AdapterType,
            payload: Self::HireApprovedPayload,
            config: Self::AdapterConfig,
        ) -> bool;
    }

    pub trait GoalCatalogAlg {
        type CompanyId;
        type GoalId;
        type Goal;
        type GoalDraft;
        type GoalPatch;

        /// Laws:
        /// - goals are company-scoped and may form a parent-child tree.
        /// - owner agents, when present, belong to the same company.
        fn list_goals(&self, company_id: Self::CompanyId) -> Vec<Self::Goal>;
        fn get_goal(&self, goal_id: Self::GoalId) -> Option<Self::Goal>;
        fn create_goal(&self, company_id: Self::CompanyId, draft: Self::GoalDraft) -> Self::Goal;
        fn update_goal(
            &self,
            goal_id: Self::GoalId,
            patch: Self::GoalPatch,
        ) -> Option<Self::Goal>;
        fn remove_goal(&self, goal_id: Self::GoalId) -> Option<Self::Goal>;
    }

    pub trait ProjectCatalogAlg {
        type CompanyId;
        type ProjectId;
        type GoalId;
        type Project;
        type ProjectDraft;
        type ProjectPatch;
        type WorkspaceId;
        type Workspace;
        type WorkspaceDraft;
        type WorkspacePatch;
        type ReferenceResolution;

        /// Laws:
        /// - normalized project shortnames are unique within a company.
        /// - a project may link to many goals while persisting the first goal as the legacy `goal_id`.
        /// - each project has at most one primary workspace.
        /// - if the primary workspace is removed and another exists, one remaining workspace becomes primary.
        /// - a workspace names at least one location: `cwd` or `repo_url`.
        fn list_projects(&self, company_id: Self::CompanyId) -> Vec<Self::Project>;
        fn list_projects_by_id(
            &self,
            company_id: Self::CompanyId,
            project_ids: Vec<Self::ProjectId>,
        ) -> Vec<Self::Project>;
        fn get_project(&self, project_id: Self::ProjectId) -> Option<Self::Project>;
        fn create_project(
            &self,
            company_id: Self::CompanyId,
            draft: Self::ProjectDraft,
        ) -> Self::Project;
        fn update_project(
            &self,
            project_id: Self::ProjectId,
            patch: Self::ProjectPatch,
        ) -> Option<Self::Project>;
        fn remove_project(&self, project_id: Self::ProjectId) -> Option<Self::Project>;
        fn list_project_workspaces(
            &self,
            project_id: Self::ProjectId,
        ) -> Vec<Self::Workspace>;
        fn create_project_workspace(
            &self,
            project_id: Self::ProjectId,
            draft: Self::WorkspaceDraft,
        ) -> Option<Self::Workspace>;
        fn update_project_workspace(
            &self,
            project_id: Self::ProjectId,
            workspace_id: Self::WorkspaceId,
            patch: Self::WorkspacePatch,
        ) -> Option<Self::Workspace>;
        fn remove_project_workspace(
            &self,
            project_id: Self::ProjectId,
            workspace_id: Self::WorkspaceId,
        ) -> Option<Self::Workspace>;
        fn resolve_project_reference(
            &self,
            company_id: Self::CompanyId,
            reference: String,
        ) -> Self::ReferenceResolution;
    }

    pub trait IssueLifecycleAlg {
        type CompanyId;
        type IssueId;
        type AgentId;
        type UserId;
        type ProjectId;
        type GoalId;
        type RunId;
        type Issue;
        type IssueDraft;
        type IssuePatch;
        type IssueFilter;
        type IssueStatus;
        type ReferenceResolution;

        /// Laws:
        /// - issue creation allocates the next company-local number and a unique identifier.
        /// - an issue has at most one assignee: agent or user.
        /// - `in_progress` requires an assignee.
        /// - checkout succeeds only if expected status and execution lock conditions hold.
        /// - release resets checkout ownership and returns the issue to `todo`.
        fn list_issues(
            &self,
            company_id: Self::CompanyId,
            filter: Self::IssueFilter,
        ) -> Vec<Self::Issue>;
        fn count_unread_touched_issues(
            &self,
            company_id: Self::CompanyId,
            user_id: Self::UserId,
            status: Option<Self::IssueStatus>,
        ) -> i64;
        fn get_issue(&self, issue_id: Self::IssueId) -> Option<Self::Issue>;
        fn get_issue_by_identifier(&self, identifier: String) -> Option<Self::Issue>;
        fn create_issue(
            &self,
            company_id: Self::CompanyId,
            draft: Self::IssueDraft,
        ) -> Self::Issue;
        fn update_issue(
            &self,
            issue_id: Self::IssueId,
            patch: Self::IssuePatch,
        ) -> Option<Self::Issue>;
        fn remove_issue(&self, issue_id: Self::IssueId) -> Option<Self::Issue>;
        fn checkout_issue(
            &self,
            issue_id: Self::IssueId,
            agent_id: Self::AgentId,
            expected_statuses: Vec<Self::IssueStatus>,
            checkout_run_id: Option<Self::RunId>,
        ) -> Option<Self::Issue>;
        fn assert_checkout_owner(
            &self,
            issue_id: Self::IssueId,
            agent_id: Self::AgentId,
            actor_run_id: Option<Self::RunId>,
        ) -> Option<Self::Issue>;
        fn release_issue(
            &self,
            issue_id: Self::IssueId,
            actor_agent_id: Option<Self::AgentId>,
            actor_run_id: Option<Self::RunId>,
        ) -> Option<Self::Issue>;
        fn resolve_issue_reference(
            &self,
            company_id: Self::CompanyId,
            reference: String,
        ) -> Self::ReferenceResolution;
    }

    pub trait IssueMetadataAlg {
        type CompanyId;
        type IssueId;
        type CommentId;
        type UserId;
        type AgentId;
        type LabelId;
        type Label;
        type Comment;
        type Attachment;
        type AttachmentDraft;

        /// Laws:
        /// - comments and labels are company-scoped through their issue.
        /// - adding a comment updates issue recency.
        /// - read state is per user per issue and overwrites `last_read_at`.
        /// - an attachment comment, when present, belongs to the same company and issue as the attachment.
        /// - each asset appears in at most one issue-attachment link.
        fn mark_issue_read(
            &self,
            company_id: Self::CompanyId,
            issue_id: Self::IssueId,
            user_id: Self::UserId,
        );
        fn list_issue_labels(&self, company_id: Self::CompanyId) -> Vec<Self::Label>;
        fn get_issue_label(&self, label_id: Self::LabelId) -> Option<Self::Label>;
        fn create_issue_label(
            &self,
            company_id: Self::CompanyId,
            name: String,
            color: String,
        ) -> Self::Label;
        fn delete_issue_label(&self, label_id: Self::LabelId) -> Option<Self::Label>;
        fn list_issue_comments(&self, issue_id: Self::IssueId) -> Vec<Self::Comment>;
        fn get_issue_comment(&self, comment_id: Self::CommentId) -> Option<Self::Comment>;
        fn add_issue_comment(
            &self,
            issue_id: Self::IssueId,
            body: String,
            author_agent_id: Option<Self::AgentId>,
            author_user_id: Option<Self::UserId>,
        ) -> Option<Self::Comment>;
        fn create_issue_attachment(
            &self,
            draft: Self::AttachmentDraft,
        ) -> Option<Self::Attachment>;
        fn list_issue_attachments(&self, issue_id: Self::IssueId) -> Vec<Self::Attachment>;
        fn remove_issue_attachment(&self, attachment_id: String) -> Option<Self::Attachment>;
    }

    pub trait ApprovalFlowAlg {
        type CompanyId;
        type ApprovalId;
        type AgentId;
        type UserId;
        type Approval;
        type ApprovalDraft;
        type ApprovalPayload;

        /// Laws:
        /// - approvals move through `pending`, `revision_requested`, `approved`, or `rejected`.
        /// - approve and reject are defined only for `pending` and `revision_requested`.
        /// - request-revision is defined only for `pending`.
        /// - `hire_agent` approval either activates an existing pending agent or creates a new idle agent from payload.
        /// - rejecting `hire_agent` terminates the pending agent when payload identifies one.
        fn list_approvals(
            &self,
            company_id: Self::CompanyId,
            status: Option<String>,
        ) -> Vec<Self::Approval>;
        fn get_approval(&self, approval_id: Self::ApprovalId) -> Option<Self::Approval>;
        fn create_approval(
            &self,
            company_id: Self::CompanyId,
            draft: Self::ApprovalDraft,
        ) -> Self::Approval;
        fn approve_approval(
            &self,
            approval_id: Self::ApprovalId,
            user_id: Self::UserId,
            decision_note: Option<String>,
        ) -> Option<Self::Approval>;
        fn reject_approval(
            &self,
            approval_id: Self::ApprovalId,
            user_id: Self::UserId,
            decision_note: Option<String>,
        ) -> Option<Self::Approval>;
        fn request_approval_revision(
            &self,
            approval_id: Self::ApprovalId,
            user_id: Self::UserId,
            decision_note: Option<String>,
        ) -> Option<Self::Approval>;
        fn resubmit_approval(
            &self,
            approval_id: Self::ApprovalId,
            payload: Option<Self::ApprovalPayload>,
        ) -> Option<Self::Approval>;
        fn list_approval_comments(&self, approval_id: Self::ApprovalId) -> Vec<String>;
        fn add_approval_comment(
            &self,
            approval_id: Self::ApprovalId,
            body: String,
            author_agent_id: Option<Self::AgentId>,
            author_user_id: Option<Self::UserId>,
        ) -> Option<String>;
    }

    pub trait ApprovalIssueLinkAlg {
        type CompanyId;
        type IssueId;
        type ApprovalId;
        type AgentId;
        type UserId;
        type IssueApprovalLink;

        /// Laws:
        /// - issue/approval linkage is many-to-many per company.
        /// - a given issue/approval pair is unique.
        fn list_issue_approval_links(
            &self,
            issue_id: Self::IssueId,
        ) -> Vec<Self::IssueApprovalLink>;
        fn link_issue_approval(
            &self,
            company_id: Self::CompanyId,
            issue_id: Self::IssueId,
            approval_id: Self::ApprovalId,
            linked_by_agent_id: Option<Self::AgentId>,
            linked_by_user_id: Option<Self::UserId>,
        ) -> Self::IssueApprovalLink;
        fn unlink_issue_approval(
            &self,
            issue_id: Self::IssueId,
            approval_id: Self::ApprovalId,
        ) -> Option<Self::IssueApprovalLink>;
    }

    pub trait InviteJoinAlg {
        type CompanyId;
        type InviteId;
        type Invite;
        type InviteDraft;
        type JoinRequestId;
        type JoinRequest;
        type JoinDraft;
        type ClaimSecret;
        type JoinDefaults;
        type UserId;

        /// Laws:
        /// - invite tokens are stored and compared by hash, never plaintext.
        /// - revoked or expired invites cannot be accepted.
        /// - at most one join request exists per invite.
        /// - approved join requests may create an agent, a membership, or both.
        /// - claim secrets are single-use and time bounded.
        fn list_invites(&self, company_id: Self::CompanyId) -> Vec<Self::Invite>;
        fn get_invite(&self, invite_id: Self::InviteId) -> Option<Self::Invite>;
        fn create_invite(
            &self,
            company_id: Self::CompanyId,
            draft: Self::InviteDraft,
            invited_by_user_id: Option<Self::UserId>,
        ) -> Self::Invite;
        fn revoke_invite(&self, invite_id: Self::InviteId) -> Option<Self::Invite>;
        fn accept_invite(
            &self,
            plaintext_token: String,
            draft: Self::JoinDraft,
        ) -> Option<Self::JoinRequest>;
        fn get_join_request(
            &self,
            join_request_id: Self::JoinRequestId,
        ) -> Option<Self::JoinRequest>;
        fn list_join_requests(
            &self,
            company_id: Self::CompanyId,
        ) -> Vec<Self::JoinRequest>;
        fn approve_join_request(
            &self,
            join_request_id: Self::JoinRequestId,
            approved_by_user_id: Self::UserId,
        ) -> Option<Self::JoinRequest>;
        fn reject_join_request(
            &self,
            join_request_id: Self::JoinRequestId,
            rejected_by_user_id: Self::UserId,
        ) -> Option<Self::JoinRequest>;
        fn consume_join_claim_secret(
            &self,
            join_request_id: Self::JoinRequestId,
            claim_secret: Self::ClaimSecret,
        ) -> bool;
        fn build_join_defaults(
            &self,
            invite_id: Self::InviteId,
        ) -> Option<Self::JoinDefaults>;
    }

    pub trait HeartbeatOrchestrationAlg {
        type CompanyId;
        type AgentId;
        type IssueId;
        type RunId;
        type WakeRequestId;
        type WakeSource;
        type TriggerDetail;
        type ContextSnapshot;
        type WakeRequest;
        type Run;
        type RunEvent;
        type RunLog;
        type RuntimeOutcome;

        /// Laws:
        /// - heartbeats are queued via wake requests and realized as runs.
        /// - same-scope queued or running wakes coalesce by merging context when policy permits.
        /// - issue-scoped wakes defer while another execution run holds the issue execution lock.
        /// - issue-comment mention wakes bypass the normal issue execution lock deferral.
        /// - cancellation first signals graceful stop, then forces termination after grace timeout.
        /// - timer wakes respect per-agent heartbeat policy.
        fn list_runs(
            &self,
            company_id: Self::CompanyId,
            agent_id: Option<Self::AgentId>,
            limit: Option<i64>,
        ) -> Vec<Self::Run>;
        fn get_run(&self, run_id: Self::RunId) -> Option<Self::Run>;
        fn list_run_events(
            &self,
            run_id: Self::RunId,
            after_seq: i64,
            limit: i64,
        ) -> Vec<Self::RunEvent>;
        fn read_run_log(&self, run_id: Self::RunId) -> Option<Self::RunLog>;
        fn invoke_agent(
            &self,
            agent_id: Self::AgentId,
            source: Self::WakeSource,
            context: Self::ContextSnapshot,
            trigger: Self::TriggerDetail,
            actor_type: Option<String>,
            actor_id: Option<String>,
        ) -> Option<Self::Run>;
        fn wake_agent(
            &self,
            agent_id: Self::AgentId,
            source: Self::WakeSource,
            trigger: Self::TriggerDetail,
            reason: Option<String>,
            context: Self::ContextSnapshot,
        ) -> Option<Self::Run>;
        fn tick_heartbeat_timers(&self);
        fn reap_orphaned_runs(&self);
        fn cancel_run(&self, run_id: Self::RunId) -> Option<Self::Run>;
        fn cancel_active_runs_for_agent(
            &self,
            agent_id: Self::AgentId,
        ) -> Vec<Self::Run>;
        fn execute_run(&self, run_id: Self::RunId) -> Option<Self::RuntimeOutcome>;
    }

    pub trait RuntimeSessionAlg {
        type AgentId;
        type CompanyId;
        type RunId;
        type RuntimeState;
        type TaskSession;
        type TaskKey;

        /// Laws:
        /// - each agent has at most one runtime-state row.
        /// - runtime state aggregates long-lived totals and resumable session identity.
        /// - task sessions are unique per company, agent, adapter, and task key.
        /// - runtime reset clears task sessions selectively or globally.
        fn get_runtime_state(&self, agent_id: Self::AgentId) -> Option<Self::RuntimeState>;
        fn list_task_sessions(&self, agent_id: Self::AgentId) -> Vec<Self::TaskSession>;
        fn reset_runtime_session(
            &self,
            agent_id: Self::AgentId,
            task_key: Option<Self::TaskKey>,
        ) -> Option<Self::RuntimeState>;
        fn get_task_session(
            &self,
            company_id: Self::CompanyId,
            agent_id: Self::AgentId,
            adapter_type: String,
            task_key: Self::TaskKey,
        ) -> Option<Self::TaskSession>;
        fn upsert_task_session(&self, task_session: Self::TaskSession) -> Self::TaskSession;
        fn clear_task_sessions(
            &self,
            company_id: Self::CompanyId,
            agent_id: Self::AgentId,
            task_key: Option<Self::TaskKey>,
            adapter_type: Option<String>,
        ) -> Vec<Self::TaskSession>;
        fn update_runtime_state(
            &self,
            agent_id: Self::AgentId,
            run_id: Self::RunId,
            state: Self::RuntimeState,
        ) -> Option<Self::RuntimeState>;
    }

    pub trait CostLedgerAlg {
        type CompanyId;
        type AgentId;
        type CostEventId;
        type CostEvent;
        type CostEventDraft;
        type DateRange;
        type CompanyCostSummary;
        type AgentCostSummary;
        type ProjectCostSummary;

        /// Laws:
        /// - every cost event belongs to exactly one company and agent.
        /// - recording a cost event increments both agent and company spend counters.
        /// - agents auto-pause when positive monthly budget is reached.
        /// - company and project summaries are aggregations, never direct writes.
        fn create_cost_event(
            &self,
            company_id: Self::CompanyId,
            draft: Self::CostEventDraft,
        ) -> Self::CostEvent;
        fn summarize_company_costs(
            &self,
            company_id: Self::CompanyId,
            range: Option<Self::DateRange>,
        ) -> Self::CompanyCostSummary;
        fn summarize_agent_costs(
            &self,
            company_id: Self::CompanyId,
            range: Option<Self::DateRange>,
        ) -> Vec<Self::AgentCostSummary>;
        fn summarize_project_costs(
            &self,
            company_id: Self::CompanyId,
            range: Option<Self::DateRange>,
        ) -> Vec<Self::ProjectCostSummary>;
    }

    pub trait ActivityAuditAlg {
        type CompanyId;
        type ActivityEntry;
        type ActivityFilter;
        type ActivityWrite;

        /// Laws:
        /// - mutating actions may be expressed as append-only activity entries.
        /// - run-linked activity preserves causal links from mutation to heartbeat run.
        fn list_activity(
            &self,
            company_id: Self::CompanyId,
            filter: Self::ActivityFilter,
        ) -> Vec<Self::ActivityEntry>;
        fn record_activity(&self, write: Self::ActivityWrite) -> Self::ActivityEntry;
    }

    pub trait LiveEventAlg {
        type CompanyId;
        type LiveEvent;

        /// Laws:
        /// - live events are transient projections of durable state changes and log chunks.
        /// - publication is never required for correctness of durable control-plane state.
        fn publish_live_event(&self, company_id: Self::CompanyId, event: Self::LiveEvent);
    }

    pub trait DashboardProjectionAlg {
        type CompanyId;
        type DashboardSummary;
        type SidebarBadges;

        /// Laws:
        /// - dashboard summary is a read model over companies, agents, issues, approvals, and costs.
        /// - stale task count reflects in-progress issues older than the current threshold.
        /// - sidebar badges are projections over unread or pending work and add no new domain state.
        fn dashboard_summary(&self, company_id: Self::CompanyId) -> Self::DashboardSummary;
        fn sidebar_badges(&self, company_id: Self::CompanyId) -> Self::SidebarBadges;
    }

    pub trait BoardSurfaceAlg {
        type CompanyId;
        type BoardRoute;
        type BoardView;

        /// Laws:
        /// - board routes are company-prefixed except auth bootstrap, board claim, and invite landing.
        /// - when no company exists, onboarding is the only productive board surface.
        /// - board views are pure projections over control-plane state.
        fn board_view(
            &self,
            company_id: Self::CompanyId,
            route: Self::BoardRoute,
        ) -> Self::BoardView;
        fn root_board_view(&self) -> Self::BoardView;
        fn auth_view(&self) -> Self::BoardView;
        fn board_claim_view(&self, token: String) -> Self::BoardView;
        fn invite_landing_view(&self, token: String) -> Self::BoardView;
    }

    pub trait AgentSurfaceAlg {
        type Actor;
        type AgentIdentityView;
        type AssignmentView;
        type ApprovalView;
        type RunView;
        type CostView;

        /// Laws:
        /// - the agent surface exposes only the calling agent's identity, assignments, approvals, run state, and cost hooks.
        /// - all agent-side mutations remain company-scoped to the agent's own company.
        fn agent_identity_view(&self, actor: Self::Actor) -> Option<Self::AgentIdentityView>;
        fn agent_assignment_view(&self, actor: Self::Actor) -> Option<Self::AssignmentView>;
        fn agent_approval_view(&self, actor: Self::Actor) -> Option<Self::ApprovalView>;
        fn agent_run_view(&self, actor: Self::Actor) -> Option<Self::RunView>;
        fn agent_cost_view(&self, actor: Self::Actor) -> Option<Self::CostView>;
    }

    pub trait CliFacadeAlg {
        type SetupCommand;
        type SetupResult;
        type ControlCommand;
        type ControlResult;
        type ContextProfile;

        /// Laws:
        /// - setup commands operate on local installation, configuration, health checks, and bootstrap.
        /// - control commands are API clients over the same semantics as board and agent surfaces.
        /// - context profiles provide default api/auth/company bindings without changing server semantics.
        fn run_setup_command(&self, command: Self::SetupCommand) -> Self::SetupResult;
        fn run_control_command(&self, command: Self::ControlCommand) -> Self::ControlResult;
        fn list_context_profiles(&self) -> Vec<Self::ContextProfile>;
        fn active_context_profile(&self) -> Option<Self::ContextProfile>;
    }
}

pub mod composition {
    use super::algebras::*;

    pub fn board_companies<C>(companies: &C) -> Vec<C::Company>
    where
        C: CompanyCatalogAlg,
    {
        companies.list_companies()
    }

    pub fn board_company_stats<C>(companies: &C) -> Vec<C::CompanyStats>
    where
        C: CompanyCatalogAlg,
    {
        companies.company_stats()
    }

    pub fn board_dashboard<D>(
        dashboard: &D,
        company_id: D::CompanyId,
    ) -> D::DashboardSummary
    where
        D: DashboardProjectionAlg,
    {
        dashboard.dashboard_summary(company_id)
    }

    pub fn board_badges<D>(
        dashboard: &D,
        company_id: D::CompanyId,
    ) -> D::SidebarBadges
    where
        D: DashboardProjectionAlg,
    {
        dashboard.sidebar_badges(company_id)
    }

    pub fn board_route<S>(surface: &S, company_id: S::CompanyId, route: S::BoardRoute) -> S::BoardView
    where
        S: BoardSurfaceAlg,
    {
        surface.board_view(company_id, route)
    }

    pub fn agent_identity<S>(
        surface: &S,
        actor: S::Actor,
    ) -> Option<S::AgentIdentityView>
    where
        S: AgentSurfaceAlg,
    {
        surface.agent_identity_view(actor)
    }

    pub fn agent_assignments<S>(
        surface: &S,
        actor: S::Actor,
    ) -> Option<S::AssignmentView>
    where
        S: AgentSurfaceAlg,
    {
        surface.agent_assignment_view(actor)
    }

    pub fn invoke_heartbeat<H>(
        heartbeat: &H,
        agent_id: H::AgentId,
        source: H::WakeSource,
        context: H::ContextSnapshot,
        trigger: H::TriggerDetail,
    ) -> Option<H::Run>
    where
        H: HeartbeatOrchestrationAlg,
    {
        heartbeat.invoke_agent(agent_id, source, context, trigger, None, None)
    }

    pub fn runtime_state<R>(
        runtime: &R,
        agent_id: R::AgentId,
    ) -> Option<R::RuntimeState>
    where
        R: RuntimeSessionAlg,
    {
        runtime.get_runtime_state(agent_id)
    }

    pub fn reset_runtime_state<R>(
        runtime: &R,
        agent_id: R::AgentId,
    ) -> Option<R::RuntimeState>
    where
        R: RuntimeSessionAlg,
    {
        runtime.reset_runtime_session(agent_id, None)
    }

    pub fn approve_hire<A>(
        approvals: &A,
        approval_id: A::ApprovalId,
        user_id: A::UserId,
    ) -> Option<A::Approval>
    where
        A: ApprovalFlowAlg,
    {
        approvals.approve_approval(approval_id, user_id, None)
    }

    pub fn approve_join<J>(
        join: &J,
        join_request_id: J::JoinRequestId,
        user_id: J::UserId,
    ) -> Option<J::JoinRequest>
    where
        J: InviteJoinAlg,
    {
        join.approve_join_request(join_request_id, user_id)
    }

    pub fn exported_company<P>(
        portability: &P,
        company_id: P::CompanyId,
        request: P::ExportRequest,
    ) -> P::ExportBundle
    where
        P: CompanyPortabilityAlg,
    {
        portability.export_bundle(company_id, request)
    }

    pub fn preview_import<P>(
        portability: &P,
        request: P::PreviewRequest,
    ) -> P::PreviewResult
    where
        P: CompanyPortabilityAlg,
    {
        portability.preview_import(request)
    }

    pub fn imported_company<P>(
        portability: &P,
        request: P::ImportRequest,
        actor_user_id: Option<String>,
    ) -> P::ImportResult
    where
        P: CompanyPortabilityAlg,
    {
        portability.import_bundle(request, actor_user_id)
    }

    pub fn company_secrets<S>(
        secrets: &S,
        company_id: S::CompanyId,
    ) -> Vec<S::Secret>
    where
        S: SecretCatalogAlg,
    {
        secrets.list_secrets(company_id)
    }
}

// DD -> repository mapping:
//
// DeploymentAuthAlg:
//   server/src/middleware/auth.ts
//   server/src/middleware/board-mutation-guard.ts
//   server/src/middleware/private-hostname-guard.ts
//   docs/api/authentication.md
//
// CompanyCatalogAlg:
//   server/src/services/companies.ts
//   packages/db/src/schema/companies.ts
//
// MembershipAccessAlg:
//   server/src/services/access.ts
//   packages/db/src/schema/company_memberships.ts
//   packages/db/src/schema/principal_permission_grants.ts
//   packages/db/src/schema/instance_user_roles.ts
//
// CompanyPortabilityAlg:
//   server/src/services/company-portability.ts
//
// SecretCatalogAlg:
//   server/src/services/secrets.ts
//   server/src/secrets/*
//   packages/db/src/schema/company_secrets.ts
//   packages/db/src/schema/company_secret_versions.ts
//
// AgentCatalogAlg:
//   server/src/services/agents.ts
//   packages/db/src/schema/agents.ts
//   packages/db/src/schema/agent_api_keys.ts
//   packages/db/src/schema/agent_config_revisions.ts
//
// AdapterCatalogAlg / AdapterExecutionAlg:
//   packages/adapter-utils/src/types.ts
//   server/src/adapters/*
//   packages/adapters/*
//   docs/adapters/*
//
// GoalCatalogAlg:
//   server/src/services/goals.ts
//   packages/db/src/schema/goals.ts
//
// ProjectCatalogAlg:
//   server/src/services/projects.ts
//   packages/db/src/schema/projects.ts
//   packages/db/src/schema/project_goals.ts
//   packages/db/src/schema/project_workspaces.ts
//
// IssueLifecycleAlg / IssueMetadataAlg:
//   server/src/services/issues.ts
//   packages/db/src/schema/issues.ts
//   packages/db/src/schema/issue_comments.ts
//   packages/db/src/schema/issue_labels.ts
//   packages/db/src/schema/labels.ts
//   packages/db/src/schema/issue_read_states.ts
//   packages/db/src/schema/assets.ts
//   packages/db/src/schema/issue_attachments.ts
//
// ApprovalFlowAlg / ApprovalIssueLinkAlg:
//   server/src/services/approvals.ts
//   server/src/services/issue-approvals.ts
//   packages/db/src/schema/approvals.ts
//   packages/db/src/schema/approval_comments.ts
//   packages/db/src/schema/issue_approvals.ts
//
// InviteJoinAlg:
//   server/src/routes/access.ts
//   packages/db/src/schema/invites.ts
//   packages/db/src/schema/join_requests.ts
//
// HeartbeatOrchestrationAlg / RuntimeSessionAlg:
//   server/src/services/heartbeat.ts
//   server/src/services/run-log-store.ts
//   packages/db/src/schema/agent_wakeup_requests.ts
//   packages/db/src/schema/heartbeat_runs.ts
//   packages/db/src/schema/heartbeat_run_events.ts
//   packages/db/src/schema/agent_runtime_state.ts
//   packages/db/src/schema/agent_task_sessions.ts
//
// CostLedgerAlg:
//   server/src/services/costs.ts
//   packages/db/src/schema/cost_events.ts
//
// ActivityAuditAlg:
//   server/src/services/activity.ts
//   server/src/services/activity-log.ts
//   packages/db/src/schema/activity_log.ts
//
// LiveEventAlg:
//   server/src/services/live-events.ts
//   server/src/realtime/live-events-ws.ts
//
// DashboardProjectionAlg:
//   server/src/services/dashboard.ts
//   server/src/services/sidebar-badges.ts
//
// BoardSurfaceAlg:
//   ui/src/App.tsx
//   ui/src/pages/*
//   ui/src/components/*
//
// AgentSurfaceAlg:
//   docs/agents-runtime.md
//   docs/api/*
//   skills/paperclip/SKILL.md
//
// CliFacadeAlg:
//   cli/src/index.ts
//   cli/src/commands/*
//   docs/cli/*
