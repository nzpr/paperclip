//! Owner authoring semantics for goals, projects, tasks, and annotations.

/// Meaning of authoring goals and projects.
pub trait PortfolioAuthoringAlg {
    type CompanyId;
    type GoalId;
    type ProjectId;
    type GoalDraft;
    type ProjectDraft;
    type Goal;
    type Project;
    type WorkspaceDraft;
    type Workspace;

    /// Laws:
    /// - goals form a parent-child hierarchy within a company.
    /// - projects may be linked to goals and seeded with workspace definitions.
    /// - workspace declarations are part of project authoring, not runtime execution.
    fn create_goal(&self, company_id: Self::CompanyId, draft: Self::GoalDraft) -> Self::Goal;
    fn update_goal(&self, goal_id: Self::GoalId, draft: Self::GoalDraft) -> Self::Goal;
    fn create_project(
        &self,
        company_id: Self::CompanyId,
        draft: Self::ProjectDraft,
    ) -> Self::Project;
    fn attach_workspace(
        &self,
        project_id: Self::ProjectId,
        draft: Self::WorkspaceDraft,
    ) -> Self::Workspace;
}

/// Meaning of authoring a task as workflow input.
pub trait TaskAuthoringAlg {
    type CompanyId;
    type OwnerId;
    type TaskId;
    type AgentId;
    type UserId;
    type TaskDraft;
    type TaskPatch;
    type Task;

    /// Laws:
    /// - a task is company-scoped and may reference parent, project, and goal.
    /// - task identifiers are allocated by the company, not supplied by the owner.
    /// - `in_progress` requires an assignee at authoring time as well as at execution time.
    /// - a task may have at most one assignee: agent or user.
    fn create_task(
        &self,
        company_id: Self::CompanyId,
        owner_id: Self::OwnerId,
        draft: Self::TaskDraft,
    ) -> Self::Task;
    fn update_task(&self, task_id: Self::TaskId, patch: Self::TaskPatch) -> Self::Task;
}

/// Meaning of owner-authored annotations that refine existing work.
pub trait TaskAnnotationAlg {
    type TaskId;
    type CommentId;
    type OwnerId;
    type Comment;
    type CommentBody;
    type Mention;

    /// Laws:
    /// - comments refine or redirect task interpretation without replacing task identity.
    /// - mentions are semantic wake signals, not just text decorations.
    /// - annotation order matters for subsequent workflow interpretation.
    fn comment(
        &self,
        task_id: Self::TaskId,
        owner_id: Self::OwnerId,
        body: Self::CommentBody,
    ) -> Self::Comment;
    fn mentions(&self, comment: &Self::Comment) -> Vec<Self::Mention>;
}

/// Meaning of converting owner-authored mutations into workflow-visible effects.
pub trait OwnerWorkflowProjectionAlg {
    type Task;
    type Comment;
    type WorkflowSignal;

    /// Laws:
    /// - assignment creates workflow-visible ownership candidates.
    /// - non-backlog assignment may induce a wake signal.
    /// - comments may induce mention wakes or reopen wakes without altering task identity.
    fn project_task(&self, task: &Self::Task) -> Vec<Self::WorkflowSignal>;
    fn project_comment(&self, comment: &Self::Comment) -> Vec<Self::WorkflowSignal>;
}
