//! Project definition semantics.

/// Meaning of a project as an owner-visible dependency graph.
pub trait ProjectGraphAlg {
    type ProjectId;
    type Graph;
    type NodeId;
    type Edge;
    type Node;

    /// Laws:
    /// - the graph is project-scoped.
    /// - dependencies induce a directed acyclic graph over decided nodes.
    /// - optional unresolved nodes may appear as placeholders before a concrete implementation branch is chosen.
    fn graph_for_project(&self, project_id: Self::ProjectId) -> Self::Graph;
    fn nodes(&self, graph: &Self::Graph) -> Vec<Self::Node>;
    fn edges(&self, graph: &Self::Graph) -> Vec<Self::Edge>;
}

/// Meaning of stable references to any owner-visible datum in a project.
pub trait ProjectDataAddressAlg {
    type ProjectId;
    type Graph;
    type DataRef;
    type DataPoint;

    /// Laws:
    /// - every owner-visible project datum has a stable address within the project.
    /// - addresses may point to nodes, edges, graph metadata, analysis artifacts, or ordinary project-scoped data.
    /// - filling an optional node preserves the surrounding addresses and only refines the addressed datum.
    fn project_data(&self, project_id: Self::ProjectId) -> Vec<Self::DataPoint>;
    fn graph_data(&self, graph: &Self::Graph) -> Vec<Self::DataPoint>;
    fn address_of(&self, point: &Self::DataPoint) -> Self::DataRef;
}

/// Meaning of project nodes that may be provisional or decided.
pub trait ProjectNodeStateAlg {
    type Node;
    type NodeId;
    type NodeState;
    type FilledNode;

    /// Laws:
    /// - an optional node reserves a position in the project graph without fully deciding implementation.
    /// - filling a node preserves incoming and outgoing dependency structure.
    /// - a decided node contains enough material to become executable team work.
    fn node_id(&self, node: &Self::Node) -> Self::NodeId;
    fn state(&self, node: &Self::Node) -> Self::NodeState;
    fn fill(&self, node: &Self::Node, filled: Self::FilledNode) -> Self::Node;
}

/// Meaning of revising a project definition without destroying identity.
pub trait ProjectRevisionAlg {
    type Graph;
    type Review;
    type Correction;

    /// Laws:
    /// - the owner reviews the project graph itself, not a lossy textual summary.
    /// - corrections are applied as graph transformations.
    /// - unresolved optional nodes may be left open, explicitly filled, or forbidden.
    fn submit_for_review(&self, graph: &Self::Graph) -> Self::Review;
    fn apply_correction(&self, graph: &Self::Graph, correction: Self::Correction) -> Self::Graph;
}

/// Meaning of commentary attached to arbitrary project data points.
pub trait ProjectCommentaryAlg {
    type DataRef;
    type CommentId;
    type Comment;
    type CommentBody;

    /// Laws:
    /// - any owner-visible project datum may receive commentary through its stable address.
    /// - commentary survives project revision unless the referenced datum is explicitly removed.
    /// - commentary on unresolved optional nodes remains attached when the node is later filled.
    fn comment_on(&self, data_ref: Self::DataRef, body: Self::CommentBody) -> Self::Comment;
    fn comments_for(&self, data_ref: Self::DataRef) -> Vec<Self::Comment>;
}
