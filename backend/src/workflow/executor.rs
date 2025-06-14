use async_trait::async_trait;
use serde_json::Value;

use crate::error::AppError;
use crate::models::workflow::Node;

#[async_trait]
pub trait NodeExecutor: Send + Sync {
    async fn execute(&self, node: &Node, input: Option<Value>) -> Result<Value, AppError>;
}

// Base implementation for flow control elements

pub struct IfElseExecutor;

#[async_trait]
impl NodeExecutor for IfElseExecutor {
    async fn execute(&self, node: &Node, input: Option<Value>) -> Result<Value, AppError> {
        let input = input.ok_or_else(|| AppError::BadRequest("Input data is required".to_string()))?;
        
        // Get condition from node config
        let condition = node.data.config.get("condition")
            .ok_or_else(|| AppError::BadRequest("Condition is required".to_string()))?
            .as_str()
            .ok_or_else(|| AppError::BadRequest("Condition must be a string".to_string()))?;
        
        // Evaluate condition (simplified for now)
        let result = match condition {
            "true" => true,
            "false" => false,
            _ => {
                // In a real implementation, we would evaluate the condition against the input data
                // For now, just check if the input contains a "value" field that is true
                input.get("value")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false)
            }
        };
        
        // Return result with branch information
        Ok(serde_json::json!({
            "result": result,
            "branch": if result { "true" } else { "false" },
            "input": input
        }))
    }
}

pub struct LoopExecutor;

#[async_trait]
impl NodeExecutor for LoopExecutor {
    async fn execute(&self, node: &Node, input: Option<Value>) -> Result<Value, AppError> {
        let input = input.ok_or_else(|| AppError::BadRequest("Input data is required".to_string()))?;
        
        // Get loop configuration
        let items = input.get("items")
            .ok_or_else(|| AppError::BadRequest("Items array is required".to_string()))?
            .as_array()
            .ok_or_else(|| AppError::BadRequest("Items must be an array".to_string()))?;
        
        let current_index = input.get("current_index")
            .and_then(|v| v.as_u64())
            .unwrap_or(0) as usize;
        
        // Check if we've processed all items
        if current_index >= items.len() {
            return Ok(serde_json::json!({
                "completed": true,
                "results": input.get("results").cloned().unwrap_or(Value::Array(vec![])),
                "items": items,
                "current_index": current_index
            }));
        }
        
        // Get current item
        let current_item = &items[current_index];
        
        // In a real implementation, we would process the item here
        // For now, just return the current state
        let mut results = input.get("results")
            .and_then(|v| v.as_array().cloned())
            .unwrap_or_else(Vec::new);
        
        results.push(current_item.clone());
        
        Ok(serde_json::json!({
            "completed": false,
            "results": results,
            "items": items,
            "current_index": current_index + 1,
            "current_item": current_item
        }))
    }
}

pub struct TimerExecutor;

#[async_trait]
impl NodeExecutor for TimerExecutor {
    async fn execute(&self, node: &Node, input: Option<Value>) -> Result<Value, AppError> {
        // Get delay from node config
        let delay_seconds = node.data.config.get("delay_seconds")
            .and_then(|v| v.as_u64())
            .unwrap_or(0);
        
        // In a real implementation, we would use a proper scheduling mechanism
        // For now, just simulate a delay
        if delay_seconds > 0 {
            tokio::time::sleep(tokio::time::Duration::from_secs(delay_seconds)).await;
        }
        
        Ok(serde_json::json!({
            "timestamp": chrono::Utc::now().to_rfc3339(),
            "delay_seconds": delay_seconds,
            "input": input
        }))
    }
}