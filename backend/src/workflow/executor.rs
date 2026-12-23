use async_trait::async_trait;
use serde_json::Value;

use crate::error::AppError;
use crate::models::workflow::Node;

/// Maximum timer delay accepted from a workflow definition (one hour).
pub const MAX_TIMER_DELAY_SECONDS: u64 = 3600;
/// Maximum number of items a single loop node will process.
pub const MAX_LOOP_ITEMS: usize = 10_000;

#[async_trait]
pub trait NodeExecutor: Send + Sync {
    async fn execute(&self, node: &Node, input: Option<Value>) -> Result<Value, AppError>;
}

fn evaluate_condition(condition: &str, input: &Value) -> Result<bool, AppError> {
    let trimmed = condition.trim();
    let extract_value = || input.get("value").and_then(Value::as_bool).unwrap_or(false);
    match trimmed {
        "true" => Ok(true),
        "false" => Ok(false),
        "value" => Ok(extract_value()),
        "!value" => Ok(!extract_value()),
        other => Err(AppError::BadRequest(format!(
            "Unsupported condition expression '{other}'; expected one of: true, false, value, !value"
        ))),
    }
}

/// Conditional branching node. Outputs `{ result, branch, input }` where
/// `branch` is `"true"` or `"false"` so the engine can route outgoing edges.
pub struct IfElseExecutor;

#[async_trait]
impl NodeExecutor for IfElseExecutor {
    async fn execute(&self, node: &Node, input: Option<Value>) -> Result<Value, AppError> {
        let input = input
            .ok_or_else(|| AppError::BadRequest("Input data is required".to_string()))?;

        let condition = node
            .data
            .config
            .get("condition")
            .ok_or_else(|| AppError::BadRequest("Condition is required".to_string()))?
            .as_str()
            .ok_or_else(|| AppError::BadRequest("Condition must be a string".to_string()))?;

        let result = evaluate_condition(condition, &input)?;

        Ok(serde_json::json!({
            "result": result,
            "branch": if result { "true" } else { "false" },
            "input": input
        }))
    }
}

/// Loop node that processes the `items` array supplied in its input. Each item
/// is passed through unchanged and returned in `results`; downstream nodes can
/// consume the collected array.
pub struct LoopExecutor;

#[async_trait]
impl NodeExecutor for LoopExecutor {
    async fn execute(&self, _node: &Node, input: Option<Value>) -> Result<Value, AppError> {
        let input = input
            .ok_or_else(|| AppError::BadRequest("Input data is required".to_string()))?;

        let items = input
            .get("items")
            .ok_or_else(|| AppError::BadRequest("Items array is required".to_string()))?
            .as_array()
            .ok_or_else(|| AppError::BadRequest("Items must be an array".to_string()))?;

        if items.len() > MAX_LOOP_ITEMS {
            return Err(AppError::Validation(format!(
                "Loop input exceeds maximum of {MAX_LOOP_ITEMS} items"
            )));
        }

        let results = items.clone();
        Ok(serde_json::json!({
            "completed": true,
            "count": results.len(),
            "results": results,
            "items": items
        }))
    }
}

/// Delay node that sleeps for a bounded configured number of seconds.
pub struct TimerExecutor;

#[async_trait]
impl NodeExecutor for TimerExecutor {
    async fn execute(&self, node: &Node, input: Option<Value>) -> Result<Value, AppError> {
        let delay_seconds = match node.data.config.get("delay_seconds") {
            None => 0u64,
            Some(value) => value
                .as_u64()
                .ok_or_else(|| AppError::BadRequest("delay_seconds must be a non-negative integer".to_string()))?,
        };
        if delay_seconds > MAX_TIMER_DELAY_SECONDS {
            return Err(AppError::Validation(format!(
                "delay_seconds must not exceed {MAX_TIMER_DELAY_SECONDS} seconds"
            )));
        }

        let recurring = match node.data.config.get("recurring") {
            None => false,
            Some(value) => value
                .as_bool()
                .ok_or_else(|| AppError::BadRequest("recurring must be a boolean".to_string()))?,
        };

        if delay_seconds > 0 {
            tokio::time::sleep(tokio::time::Duration::from_secs(delay_seconds)).await;
        }

        Ok(serde_json::json!({
            "timestamp": chrono::Utc::now().to_rfc3339(),
            "delay_seconds": delay_seconds,
            "recurring": recurring,
            "input": input
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::workflow::{NodeData, Position};
    use std::collections::HashMap;

    fn node_with_config(config: HashMap<String, Value>) -> Node {
        Node {
            id: "n1".to_string(),
            node_type: "timer".to_string(),
            data: NodeData {
                label: "Node".to_string(),
                inputs: vec![],
                outputs: vec![],
                config,
            },
            position: Position { x: 0.0, y: 0.0 },
        }
    }

    #[tokio::test]
    async fn if_else_branches_on_literal_and_value() {
        let mut config = HashMap::new();
        config.insert("condition".to_string(), Value::String("value".to_string()));
        let node = node_with_config(config);

        let output = IfElseExecutor
            .execute(&node, Some(serde_json::json!({"value": true})))
            .await
            .unwrap();
        assert_eq!(output["branch"], "true");
        assert_eq!(output["result"], true);

        let output = IfElseExecutor
            .execute(&node, Some(serde_json::json!({"value": false})))
            .await
            .unwrap();
        assert_eq!(output["branch"], "false");

        let output = IfElseExecutor
            .execute(&node, Some(serde_json::json!({})))
            .await
            .unwrap();
        assert_eq!(output["branch"], "false");
    }

    #[tokio::test]
    async fn if_else_rejects_missing_and_unknown_conditions() {
        let node = node_with_config(HashMap::new());
        assert!(IfElseExecutor.execute(&node, Some(serde_json::json!({}))).await.is_err());

        let mut config = HashMap::new();
        config.insert(
            "condition".to_string(),
            Value::String("process.exit()".to_string()),
        );
        let node = node_with_config(config);
        assert!(IfElseExecutor.execute(&node, Some(serde_json::json!({}))).await.is_err());

        let mut config = HashMap::new();
        config.insert("condition".to_string(), Value::String("true".to_string()));
        let node = node_with_config(config);
        assert!(IfElseExecutor.execute(&node, None).await.is_err());
    }

    #[tokio::test]
    async fn loop_processes_items_and_limits_input_size() {
        let node = node_with_config(HashMap::new());
        let output = LoopExecutor
            .execute(&node, Some(serde_json::json!({"items": [1, 2, 3]})))
            .await
            .unwrap();
        assert_eq!(output["completed"], true);
        assert_eq!(output["count"], 3);
        assert_eq!(output["results"], serde_json::json!([1, 2, 3]));

        assert!(LoopExecutor
            .execute(&node, Some(serde_json::json!({"items": "not-an-array"})))
            .await
            .is_err());
        assert!(LoopExecutor
            .execute(&node, Some(serde_json::json!({})))
            .await
            .is_err());
        let huge = vec![0u8; MAX_LOOP_ITEMS + 1];
        assert!(LoopExecutor
            .execute(&node, Some(serde_json::json!({"items": huge})))
            .await
            .is_err());
    }

    #[tokio::test]
    async fn timer_validates_delay_and_limits_it() {
        let node = node_with_config(HashMap::new());
        let output = TimerExecutor
            .execute(&node, Some(serde_json::json!({"ok": true})))
            .await
            .unwrap();
        assert_eq!(output["delay_seconds"], 0);
        assert_eq!(output["input"]["ok"], true);

        let mut config = HashMap::new();
        config.insert(
            "delay_seconds".to_string(),
            Value::Number(serde_json::Number::from(MAX_TIMER_DELAY_SECONDS + 1)),
        );
        let node = node_with_config(config);
        assert!(TimerExecutor.execute(&node, None).await.is_err());

        let mut config = HashMap::new();
        config.insert("delay_seconds".to_string(), Value::String("10".to_string()));
        let node = node_with_config(config);
        assert!(TimerExecutor.execute(&node, None).await.is_err());
    }
}
