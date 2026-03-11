//! Organization and work-graph semantics.
//!
//! This module captures the structure that execution ranges over: company,
//! reporting tree, goal tree, project index, and issue forest.

/// Meaning of a company-scoped workflow organization.
pub trait OrganizationAlg {
    type CompanyId;
    type AgentId;
    type GoalId;
    type ProjectId;
    type IssueId;
    type Agent;
    type Goal;
    type Project;
    type Issue;

    /// Laws:
    /// - every agent, goal, project, and issue belongs to exactly one company.
    /// - agent reporting edges form an acyclic rooted tree per company.
    /// - goal parent edges form an acyclic rooted tree per company.
    /// - issue parent edges form a finite forest per company.
    fn agents_in_company(&self, company_id: Self::CompanyId) -> Vec<Self::Agent>;
    fn goals_in_company(&self, company_id: Self::CompanyId) -> Vec<Self::Goal>;
    fn projects_in_company(&self, company_id: Self::CompanyId) -> Vec<Self::Project>;
    fn issues_in_company(&self, company_id: Self::CompanyId) -> Vec<Self::Issue>;
}

/// Meaning of resolving the scope in which a unit of work is interpreted.
pub trait WorkScopeAlg {
    type IssueId;
    type Issue;
    type Goal;
    type Project;
    type Scope;

    /// Laws:
    /// - an issue's effective scope is derived from the issue itself plus its ancestry.
    /// - project and goal context may be supplied directly or inherited from ancestors.
    /// - scope resolution is deterministic for the same issue graph.
    fn issue_ancestors(&self, issue_id: Self::IssueId) -> Vec<Self::Issue>;
    fn effective_scope(&self, issue_id: Self::IssueId) -> Self::Scope;
    fn project_for_scope(&self, scope: &Self::Scope) -> Option<Self::Project>;
    fn goal_for_scope(&self, scope: &Self::Scope) -> Option<Self::Goal>;
}

/// Meaning of interpreting a project definition as executable work.
///
/// The system interprets an issue tree with inherited context. That is closest
/// to a histomorphism: each node is viewed together with its ancestry-derived
/// annotations and previously materialized context.
pub trait WorkHistomorphismAlg {
    type IssueId;
    type AnnotatedNode;
    type DerivedContext;

    /// Laws:
    /// - derivation retains the node's ancestry, not just its local payload.
    /// - derived context is stable until the issue/project/goal graph changes.
    /// - descendants can be interpreted using parent-derived context without reintroducing ambiguity.
    fn annotate_issue(&self, issue_id: Self::IssueId) -> Self::AnnotatedNode;
    fn derive_context(&self, issue_id: Self::IssueId) -> Self::DerivedContext;
}
