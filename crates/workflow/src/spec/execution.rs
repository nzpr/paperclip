//! Workflow execution formalism for wakeups, locks, runs, and agent invocation.

use agent::spec::AgentAlg;

/// Meaning of turning external stimuli into candidate work for an agent.
pub trait WakeupAlg {
    type AgentId;
    type Wake;
    type WakeSource;
    type TaskKey;
    type Run;

    /// Laws:
    /// - a wake is scoped either globally to an agent or locally to a task key / issue.
    /// - same-scope wakes may coalesce into an existing queued or running run.
    /// - issue-scoped wakes may be deferred while another execution lock owns the issue.
    fn enqueue_wake(&self, agent_id: Self::AgentId, wake: Self::Wake) -> Option<Self::Run>;
    fn task_key_of_wake(&self, wake: &Self::Wake) -> Option<Self::TaskKey>;
    fn source_of_wake(&self, wake: &Self::Wake) -> Self::WakeSource;
}

/// Meaning of issue execution serialization.
pub trait ExecutionLockAlg {
    type IssueId;
    type RunId;
    type AgentId;

    /// Laws:
    /// - at most one active run may hold the execution lock for an issue.
    /// - lock release may promote exactly one deferred wake into a queued run.
    /// - checkout and execution lock must agree when a run works an issue.
    fn holder(&self, issue_id: Self::IssueId) -> Option<(Self::RunId, Self::AgentId)>;
    fn acquire(
        &self,
        issue_id: Self::IssueId,
        run_id: Self::RunId,
        agent_id: Self::AgentId,
    ) -> bool;
    fn release(&self, issue_id: Self::IssueId, run_id: Self::RunId);
}

/// Meaning of the heartbeat run lifecycle.
pub trait RunLifecycleAlg {
    type RunId;
    type Run;
    type Status;
    type ExecutionResult;

    /// Laws:
    /// - runs move from `queued` to `running` to a terminal status.
    /// - cancellation dominates successful execution if the run was cancelled before finalization.
    /// - timeout is terminal and distinct from generic failure.
    fn claim(&self, run_id: Self::RunId) -> Option<Self::Run>;
    fn finalize(&self, run_id: Self::RunId, result: Self::ExecutionResult) -> Self::Status;
    fn cancel(&self, run_id: Self::RunId) -> Option<Self::Run>;
}

/// Meaning of resumable workflow state.
pub trait SessionFormalismAlg {
    type AgentId;
    type TaskKey;
    type Session;
    type Workspace;
    type RuntimeState;

    /// Laws:
    /// - global runtime state tracks the last resumable session for the agent.
    /// - task sessions refine runtime state by `(agent, implementation, task_key)`.
    /// - workspace resolution prefers project workspace, then task-session workspace, then agent home.
    /// - certain wakes intentionally discard task-session continuity.
    fn runtime_state(&self, agent_id: Self::AgentId) -> Option<Self::RuntimeState>;
    fn task_session(
        &self,
        agent_id: Self::AgentId,
        task_key: Self::TaskKey,
    ) -> Option<Self::Session>;
    fn resolve_workspace(
        &self,
        agent_id: Self::AgentId,
        task_key: Option<Self::TaskKey>,
        session: Option<&Self::Session>,
    ) -> Self::Workspace;
    fn should_reset_task_session(&self, task_key: Option<Self::TaskKey>) -> bool;
}

/// Meaning of binding workflow work items to a generic agent interface.
pub trait WorkflowAgentBindingAlg {
    type Agent: AgentAlg;
    type AgentId;
    type WorkItemId;
    type Assignment;
    type DerivedContext;

    /// Laws:
    /// - workflow owns assignment and context derivation.
    /// - agent request construction depends only on the selected work item and its derived context.
    /// - workflow observes agent responses through the abstract agent interface, not implementation details.
    fn assignment_for(&self, work_item_id: Self::WorkItemId) -> Option<Self::Assignment>;
    fn assigned_agent(&self, assignment: &Self::Assignment) -> Self::AgentId;
    fn request_for(
        &self,
        work_item_id: Self::WorkItemId,
        context: &Self::DerivedContext,
    ) -> <Self::Agent as AgentAlg>::Request;
}
