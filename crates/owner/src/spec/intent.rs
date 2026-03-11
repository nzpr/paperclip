//! Owner intent semantics.

/// Meaning of the human-side declaration that introduces work into the system.
pub trait OwnerIntentAlg {
    type CompanyId;
    type OwnerId;
    type GoalDraft;
    type ProjectDraft;
    type TaskDraft;
    type Intent;

    /// Laws:
    /// - owner intent is company-scoped.
    /// - an intent may introduce or refine goals, projects, and tasks.
    /// - intent is declarative: it describes desired work structure, not execution steps.
    fn define_goal(
        &self,
        company_id: Self::CompanyId,
        owner_id: Self::OwnerId,
        draft: Self::GoalDraft,
    ) -> Self::Intent;
    fn define_project(
        &self,
        company_id: Self::CompanyId,
        owner_id: Self::OwnerId,
        draft: Self::ProjectDraft,
    ) -> Self::Intent;
    fn define_task(
        &self,
        company_id: Self::CompanyId,
        owner_id: Self::OwnerId,
        draft: Self::TaskDraft,
    ) -> Self::Intent;
}

/// Meaning of lowering owner intent into workflow-shaped declarations.
pub trait OwnerIntentLoweringAlg {
    type Intent;
    type GoalDefinition;
    type ProjectDefinition;
    type TaskDefinition;

    /// Laws:
    /// - lowering is deterministic for the same owner intent.
    /// - lowered tasks carry enough structure to join the workflow graph.
    /// - parent/project/goal references are preserved or made explicit during lowering.
    fn lower_goals(&self, intent: &Self::Intent) -> Vec<Self::GoalDefinition>;
    fn lower_projects(&self, intent: &Self::Intent) -> Vec<Self::ProjectDefinition>;
    fn lower_tasks(&self, intent: &Self::Intent) -> Vec<Self::TaskDefinition>;
}
