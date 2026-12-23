use std::collections::{HashMap, HashSet, VecDeque};

use serde_json::Value;

use crate::error::AppError;
use crate::models::workflow::{Edge, Node, WorkflowDefinition};

/// Validate that a workflow graph is structurally sound and acyclic.
pub fn validate_definition(definition: &WorkflowDefinition) -> Result<(), AppError> {
    if definition.nodes.is_empty() {
        return Err(AppError::Validation(
            "Workflow definition must contain at least one node".to_string(),
        ));
    }

    let mut node_ids = HashSet::new();
    for node in &definition.nodes {
        if node.id.trim().is_empty() {
            return Err(AppError::Validation(
                "Node id must not be empty".to_string(),
            ));
        }
        if !node_ids.insert(node.id.as_str()) {
            return Err(AppError::Validation(format!(
                "Duplicate node id: {}",
                node.id
            )));
        }
        if node.node_type.trim().is_empty() {
            return Err(AppError::Validation(format!(
                "Node '{}' must have a node type",
                node.id
            )));
        }
    }

    let mut edge_ids = HashSet::new();
    for edge in &definition.edges {
        if edge.id.trim().is_empty() {
            return Err(AppError::Validation(
                "Edge id must not be empty".to_string(),
            ));
        }
        if !edge_ids.insert(edge.id.as_str()) {
            return Err(AppError::Validation(format!(
                "Duplicate edge id: {}",
                edge.id
            )));
        }
        if !node_ids.contains(edge.source.as_str()) {
            return Err(AppError::Validation(format!(
                "Edge '{}' references unknown source node '{}'",
                edge.id, edge.source
            )));
        }
        if !node_ids.contains(edge.target.as_str()) {
            return Err(AppError::Validation(format!(
                "Edge '{}' references unknown target node '{}'",
                edge.id, edge.target
            )));
        }
        if edge.source == edge.target {
            return Err(AppError::Validation(format!(
                "Edge '{}' creates a self-loop on node '{}'",
                edge.id, edge.source
            )));
        }
    }

    // Kahn's algorithm doubles as the cycle check.
    topological_order(&definition.nodes, &definition.edges)?;
    Ok(())
}

/// Return nodes in dependency order. Returns a validation error when the graph
/// contains a cycle.
pub fn topological_order<'a>(
    nodes: &'a [Node],
    edges: &[Edge],
) -> Result<Vec<&'a Node>, AppError> {
    let index_by_id: HashMap<&str, usize> = nodes
        .iter()
        .enumerate()
        .map(|(index, node)| (node.id.as_str(), index))
        .collect();
    if index_by_id.len() != nodes.len() {
        return Err(AppError::Validation(
            "Workflow contains duplicate node ids".to_string(),
        ));
    }

    let mut indegree = vec![0usize; nodes.len()];
    let mut adjacency: Vec<Vec<usize>> = vec![Vec::new(); nodes.len()];
    for edge in edges {
        let source = *index_by_id.get(edge.source.as_str()).ok_or_else(|| {
            AppError::Validation(format!("Unknown source node '{}'", edge.source))
        })?;
        let target = *index_by_id.get(edge.target.as_str()).ok_or_else(|| {
            AppError::Validation(format!("Unknown target node '{}'", edge.target))
        })?;
        adjacency[source].push(target);
        indegree[target] += 1;
    }

    let mut queue: VecDeque<usize> = indegree
        .iter()
        .enumerate()
        .filter(|(_, degree)| **degree == 0)
        .map(|(index, _)| index)
        .collect();
    let mut ordered = Vec::with_capacity(nodes.len());

    while let Some(index) = queue.pop_front() {
        ordered.push(&nodes[index]);
        for &next in &adjacency[index] {
            indegree[next] -= 1;
            if indegree[next] == 0 {
                queue.push_back(next);
            }
        }
    }

    if ordered.len() != nodes.len() {
        return Err(AppError::Validation(
            "Workflow graph contains a cycle".to_string(),
        ));
    }

    Ok(ordered)
}

/// Pick the outgoing edges that should fire for a node's output.
///
/// Nodes such as `if-else` return `{ "branch": "true" | "false" }`; for those
/// only edges whose `source_handle` matches the selected branch are active.
pub fn select_outgoing_edges<'a>(
    edges: &'a [Edge],
    source_id: &str,
    output: &Value,
) -> Vec<&'a Edge> {
    let outgoing: Vec<&Edge> = edges.iter().filter(|edge| edge.source == source_id).collect();
    let Some(branch) = output.get("branch").and_then(Value::as_str) else {
        return outgoing;
    };

    let has_branch_handles = outgoing
        .iter()
        .any(|edge| edge.source_handle == "true" || edge.source_handle == "false");
    if has_branch_handles {
        outgoing
            .into_iter()
            .filter(|edge| edge.source_handle == branch)
            .collect()
    } else {
        // Generic single-output wiring: follow the edge regardless of branch.
        outgoing
    }
}

/// Merge the outputs of all active incoming edges into a single node input.
pub fn merge_inputs(inputs: Vec<Value>, fallback: Option<Value>) -> Option<Value> {
    match inputs.len() {
        0 => fallback,
        1 => inputs.into_iter().next(),
        _ => {
            if inputs.iter().all(Value::is_object) {
                let mut merged = serde_json::Map::new();
                for value in inputs {
                    if let Value::Object(map) = value {
                        merged.extend(map);
                    }
                }
                Some(Value::Object(merged))
            } else {
                Some(Value::Array(inputs))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::workflow::{NodeData, Position};
    use std::collections::HashMap;

    fn node(id: &str) -> Node {
        Node {
            id: id.to_string(),
            node_type: "timer".to_string(),
            data: NodeData {
                label: id.to_string(),
                inputs: vec![],
                outputs: vec![],
                config: HashMap::new(),
            },
            position: Position { x: 0.0, y: 0.0 },
        }
    }

    fn edge(id: &str, source: &str, target: &str) -> Edge {
        Edge {
            id: id.to_string(),
            source: source.to_string(),
            source_handle: "output".to_string(),
            target: target.to_string(),
            target_handle: "input".to_string(),
        }
    }

    #[test]
    fn validates_simple_dag() {
        let definition = WorkflowDefinition {
            workflow_id: "wf-1".to_string(),
            nodes: vec![node("a"), node("b")],
            edges: vec![edge("e1", "a", "b")],
            version: 1,
            created_at: chrono::Utc::now(),
        };
        assert!(validate_definition(&definition).is_ok());
        let order = topological_order(&definition.nodes, &definition.edges).unwrap();
        assert_eq!(order[0].id, "a");
        assert_eq!(order[1].id, "b");
    }

    #[test]
    fn rejects_empty_definition() {
        let definition = WorkflowDefinition {
            workflow_id: "wf-1".to_string(),
            nodes: vec![],
            edges: vec![],
            version: 1,
            created_at: chrono::Utc::now(),
        };
        assert!(validate_definition(&definition).is_err());
    }

    #[test]
    fn rejects_duplicate_nodes_and_edges() {
        let mut definition = WorkflowDefinition {
            workflow_id: "wf-1".to_string(),
            nodes: vec![node("a"), node("a")],
            edges: vec![],
            version: 1,
            created_at: chrono::Utc::now(),
        };
        assert!(validate_definition(&definition).is_err());

        definition.nodes = vec![node("a"), node("b")];
        definition.edges = vec![edge("e1", "a", "b"), edge("e1", "b", "a")];
        assert!(validate_definition(&definition).is_err());
    }

    #[test]
    fn rejects_dangling_edges() {
        let definition = WorkflowDefinition {
            workflow_id: "wf-1".to_string(),
            nodes: vec![node("a")],
            edges: vec![edge("e1", "a", "missing")],
            version: 1,
            created_at: chrono::Utc::now(),
        };
        assert!(validate_definition(&definition).is_err());
    }

    #[test]
    fn rejects_self_loops_and_cycles() {
        let self_loop = WorkflowDefinition {
            workflow_id: "wf-1".to_string(),
            nodes: vec![node("a")],
            edges: vec![edge("e1", "a", "a")],
            version: 1,
            created_at: chrono::Utc::now(),
        };
        assert!(validate_definition(&self_loop).is_err());

        let cycle = WorkflowDefinition {
            workflow_id: "wf-1".to_string(),
            nodes: vec![node("a"), node("b")],
            edges: vec![edge("e1", "a", "b"), edge("e2", "b", "a")],
            version: 1,
            created_at: chrono::Utc::now(),
        };
        let err = validate_definition(&cycle).unwrap_err().to_string();
        assert!(err.to_lowercase().contains("cycle"));
    }

    #[test]
    fn selects_branch_specific_edges() {
        let mut true_edge = edge("e1", "if", "a");
        true_edge.source_handle = "true".to_string();
        let mut false_edge = edge("e2", "if", "b");
        false_edge.source_handle = "false".to_string();
        let edges = vec![true_edge, false_edge];

        let output = serde_json::json!({ "branch": "true", "result": true });
        let selected = select_outgoing_edges(&edges, "if", &output);
        assert_eq!(selected.len(), 1);
        assert_eq!(selected[0].id, "e1");

        let plain = serde_json::json!({ "value": 1 });
        assert_eq!(select_outgoing_edges(&edges, "if", &plain).len(), 2);
    }

    #[test]
    fn merges_inputs() {
        assert_eq!(merge_inputs(vec![], None), None);
        assert_eq!(
            merge_inputs(vec![serde_json::json!(1)], Some(serde_json::json!(2))),
            Some(serde_json::json!(1))
        );
        assert_eq!(
            merge_inputs(
                vec![serde_json::json!({"a": 1}), serde_json::json!({"b": 2})],
                None
            ),
            Some(serde_json::json!({"a": 1, "b": 2}))
        );
        assert_eq!(
            merge_inputs(vec![serde_json::json!(1), serde_json::json!(2)], None),
            Some(serde_json::json!([1, 2]))
        );
    }
}
