//! Team semantics as a histomorphic interpretation from project to solution.

/// Meaning of the team's solution-building pass over a project definition.
pub trait ProjectHistomorphismAlg {
    type ProjectId;
    type ProjectGraph;
    type Solution;
    type Analysis;
    type Suggestion;
    type DerivedContext;

    /// Laws:
    /// - the team interprets a project definition together with its inherited graph context, not isolated nodes.
    /// - analysis and suggestions are derived from the project and remain attributable to the project graph.
    /// - repeated interpretation over a corrected project yields a revised solution rather than an unrelated fresh plan.
    fn project(&self, project_id: Self::ProjectId) -> Self::ProjectGraph;
    fn derive_context(&self, project: &Self::ProjectGraph) -> Self::DerivedContext;
    fn analyse(&self, project: &Self::ProjectGraph) -> Self::Analysis;
    fn suggestions(&self, project: &Self::ProjectGraph) -> Vec<Self::Suggestion>;
    fn solve(&self, project: &Self::ProjectGraph) -> Self::Solution;
}

/// Meaning of the owner review loop over a team-produced solution.
pub trait SolutionReviewLoopAlg {
    type Solution;
    type Review;
    type Correction;

    /// Laws:
    /// - the owner reviews the solution as a consequence of the project graph, not as disconnected free text.
    /// - corrections feed back into the underlying project definition or its admissible solution space.
    /// - review preserves the identity of the project being solved.
    fn submit_solution(&self, solution: &Self::Solution) -> Self::Review;
    fn apply_solution_correction(
        &self,
        solution: &Self::Solution,
        correction: Self::Correction,
    ) -> Self::Solution;
}
