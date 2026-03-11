//! Team management semantics.

/// Meaning of a project manager coordinating the team plan.
pub trait ProjectManagerAlg {
    type ProjectId;
    type Solution;
    type Assignment;
    type Recommendation;

    /// Laws:
    /// - the project manager operates over the project-derived solution, not isolated tasks.
    /// - assignments and recommendations must respect dependency readiness.
    /// - unresolved project nodes are tracked explicitly until filled or removed.
    fn manage(
        &self,
        project_id: Self::ProjectId,
        solution: &Self::Solution,
    ) -> Vec<Self::Assignment>;
    fn recommendations(
        &self,
        project_id: Self::ProjectId,
        solution: &Self::Solution,
    ) -> Vec<Self::Recommendation>;
}

/// Meaning of escalation from team management back to the owner.
pub trait EscalationAlg {
    type ProjectId;
    type Escalation;
    type Cause;
    type OwnerDecision;

    /// Laws:
    /// - escalation occurs when the team cannot safely decide within its current authority.
    /// - owner decisions feed back into the same project/solution management loop.
    /// - escalation preserves the unresolved cause rather than hiding it in free text.
    fn escalate(&self, project_id: Self::ProjectId, cause: Self::Cause) -> Self::Escalation;
    fn resolve(&self, escalation: Self::Escalation, decision: Self::OwnerDecision);
}
