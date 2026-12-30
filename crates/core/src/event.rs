use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EngineEvent {
    IndexProgress(IndexProgress),
    GraphDelta(GraphDelta),
    NewFindings(Vec<Finding>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IndexProgress {
    pub phase: IndexPhase,
    pub completed_files: usize,
    pub total_files: usize,
    pub current_file: Option<PathBuf>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IndexPhase {
    Scanning,
    Parsing,
    Resolving,
    Complete,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct GraphEdge {
    pub source: PathBuf,
    pub target: PathBuf,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GraphDelta {
    pub added_nodes: Vec<PathBuf>,
    pub removed_nodes: Vec<PathBuf>,
    pub added_edges: Vec<GraphEdge>,
    pub removed_edges: Vec<GraphEdge>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    pub id: String,
    pub severity: FindingSeverity,
    pub title: String,
    pub file: PathBuf,
    pub line: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FindingSeverity {
    Info,
    Warning,
    Error,
}
