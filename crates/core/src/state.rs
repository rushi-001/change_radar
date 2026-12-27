use std::collections::BTreeSet;
use std::path::PathBuf;

use crate::event::{EngineEvent, Finding, GraphDelta, GraphEdge, IndexProgress};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AppState {
    pub index_progress: Option<IndexProgress>,
    pub graph_nodes: BTreeSet<PathBuf>,
    pub graph_edges: BTreeSet<GraphEdge>,
    pub findings: Vec<Finding>,
}

impl AppState {
    pub fn apply(&mut self, event: EngineEvent) {
        match event {
            EngineEvent::IndexProgress(progress) => self.apply_index_progress(progress),
            EngineEvent::GraphDelta(delta) => self.apply_graph_delta(delta),
            EngineEvent::NewFindings(findings) => self.append_findings(findings),
        }
    }

    fn apply_index_progress(&mut self, progress: IndexProgress) {
        self.index_progress = Some(progress);
    }

    fn apply_graph_delta(&mut self, delta: GraphDelta) {
        for node in delta.removed_nodes {
            self.graph_nodes.remove(&node);
            self.graph_edges
                .retain(|edge| edge.source != node && edge.target != node);
        }
        for edge in delta.removed_edges {
            self.graph_edges.remove(&edge);
        }
        self.graph_nodes.extend(delta.added_nodes);
        self.graph_edges.extend(delta.added_edges);
    }

    fn append_findings(&mut self, findings: Vec<Finding>) {
        self.findings.extend(findings);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::event::{FindingSeverity, IndexPhase};

    fn finding(id: &str) -> Finding {
        Finding {
            id: id.to_string(),
            severity: FindingSeverity::Warning,
            title: "Broken caller".to_string(),
            file: PathBuf::from("src/app.ts"),
            line: 12,
        }
    }

    #[test]
    fn index_progress_event_updates_progress() {
        let mut state = AppState::default();
        let progress = IndexProgress {
            phase: IndexPhase::Parsing,
            completed_files: 3,
            total_files: 10,
            current_file: Some(PathBuf::from("src/main.rs")),
        };

        state.apply(EngineEvent::IndexProgress(progress.clone()));

        assert_eq!(state.index_progress, Some(progress));
    }

    #[test]
    fn graph_delta_event_adds_and_removes_nodes_and_edges() {
        let mut state = AppState::default();
        let first = PathBuf::from("src/a.ts");
        let second = PathBuf::from("src/b.ts");
        let third = PathBuf::from("src/c.ts");
        let first_edge = GraphEdge {
            source: first.clone(),
            target: second.clone(),
        };
        let second_edge = GraphEdge {
            source: second.clone(),
            target: third.clone(),
        };

        state.apply(EngineEvent::GraphDelta(GraphDelta {
            added_nodes: vec![first.clone(), second.clone(), third.clone()],
            added_edges: vec![first_edge.clone(), second_edge],
            ..Default::default()
        }));
        state.apply(EngineEvent::GraphDelta(GraphDelta {
            removed_nodes: vec![second],
            removed_edges: vec![first_edge],
            ..Default::default()
        }));

        assert_eq!(state.graph_nodes, BTreeSet::from([first, third]));
        assert!(state.graph_edges.is_empty());
    }

    #[test]
    fn new_findings_event_appends_findings() {
        let mut state = AppState::default();
        let first = finding("first");
        let second = finding("second");

        state.apply(EngineEvent::NewFindings(vec![first.clone()]));
        state.apply(EngineEvent::NewFindings(vec![second.clone()]));

        assert_eq!(state.findings, vec![first, second]);
    }
}
