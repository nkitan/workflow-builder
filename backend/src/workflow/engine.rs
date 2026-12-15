use async_trait::async_trait;
use chrono::Utc;
use mongodb::Client as MongoClient;
use serde_json::Value;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::Mutex;
use uuid::Uuid;

use crate::error::AppError;
use crate::models::workflow::{
    Edge, ExecutionStatus, Node, NodeExecutionState, WorkflowDefinition, WorkflowExecution,
};
use crate::workflow::elements::ElementRegistry;
use crate::workflow::executor::NodeExecutor;

pub struct WorkflowEngine {
    mongo_client: MongoClient,
    element_registry: Arc<ElementRegistry>,
    active_executions: Arc<Mutex<HashMap<String, Arc<Mutex<WorkflowExecution>>>>>,
}

impl WorkflowEngine {
    pub fn new(mongo_client: MongoClient, element_registry: Arc<ElementRegistry>) -> Self {
        Self {
            mongo_client,
            element_registry,
            active_executions: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub async fn execute_workflow(
        &self,
        workflow_id: &str,
        definition: &WorkflowDefinition,
        input_data: Option<Value>,
    ) -> Result<String, AppError> {
        // Create a new execution record
        let execution_id = Uuid::new_v4().to_string();
        
        let execution = WorkflowExecution {
            id: execution_id.clone(),
            workflow_id: workflow_id.to_string(),
            status: ExecutionStatus::Running,
            started_at: Utc::now(),
            completed_at: None,
            node_states: HashMap::new(),
            input_data: input_data.clone(),
            output_data: None,
            error: None,
        };
        
        // Store execution in MongoDB
        let executions_coll = self.mongo_client
            .database("workflow_builder")
            .collection("workflow_executions");
        
        executions_coll
            .insert_one(mongodb::bson::to_document(&execution)?, None)
            .await?;
        
        // Add to active executions
        let execution_mutex = Arc::new(Mutex::new(execution));
        self.active_executions.lock().await.insert(execution_id.clone(), execution_mutex.clone());
        
        // Start execution in background
        let engine_clone = self.clone();
        let definition_clone = definition.clone();
        tokio::spawn(async move {
            if let Err(e) = engine_clone.run_workflow(execution_mutex, definition_clone).await {
                log::error!("Workflow execution error: {}", e);
            }
        });
        
        Ok(execution_id)
    }
    
    async fn run_workflow(
        &self,
        execution: Arc<Mutex<WorkflowExecution>>,
        definition: WorkflowDefinition,
    ) -> Result<(), AppError> {
        // Find start nodes (nodes with no incoming edges)
        let start_nodes = self.find_start_nodes(&definition.nodes, &definition.edges);
        
        // Execute start nodes
        for node in start_nodes {
            self.execute_node(execution.clone(), node, &definition, None).await?;
        }
        
        // Update execution status to completed
        let mut execution_guard = execution.lock().await;
        execution_guard.status = ExecutionStatus::Completed;
        execution_guard.completed_at = Some(Utc::now());
        
        // Update in MongoDB
        let executions_coll = self.mongo_client
            .database("workflow_builder")
            .collection("workflow_executions");
        
        executions_coll
            .replace_one(
                mongodb::bson::doc! { "id": execution_guard.id.clone() },
                mongodb::bson::to_document(&*execution_guard)?,
                None,
            )
            .await?;
        
        // Remove from active executions
        self.active_executions.lock().await.remove(&execution_guard.id);
        
        Ok(())
    }
    
    fn find_start_nodes<'a>(&self, nodes: &'a [Node], edges: &[Edge]) -> Vec<&'a Node> {
        nodes
            .iter()
            .filter(|node| {
                !edges.iter().any(|edge| edge.target == node.id)
            })
            .collect()
    }
    
    async fn execute_node(
        &self,
        execution: Arc<Mutex<WorkflowExecution>>,
        node: &Node,
        definition: &WorkflowDefinition,
        input_data: Option<Value>,
    ) -> Result<(), AppError> {
        // Get node executor from registry
        let executor = self.element_registry.get_executor(&node.node_type)?;
        
        // Update node state to running
        {
            let mut execution_guard = execution.lock().await;
            execution_guard.node_states.insert(
                node.id.clone(),
                NodeExecutionState {
                    status: ExecutionStatus::Running,
                    started_at: Some(Utc::now()),
                    completed_at: None,
                    input_data: input_data.clone(),
                    output_data: None,
                    error: None,
                },
            );
            
            // Update in MongoDB
            let executions_coll = self.mongo_client
                .database("workflow_builder")
                .collection("workflow_executions");
            
            executions_coll
                .replace_one(
                    mongodb::bson::doc! { "id": execution_guard.id.clone() },
                    mongodb::bson::to_document(&*execution_guard)?,
                    None,
                )
                .await?;
        }
        
        // Execute node
        let result = executor.execute(node, input_data).await;
        
        // Update node state based on result
        let mut execution_guard = execution.lock().await;
        let node_state = execution_guard.node_states.get_mut(&node.id).unwrap();
        
        match result {
            Ok(output) => {
                node_state.status = ExecutionStatus::Completed;
                node_state.completed_at = Some(Utc::now());
                node_state.output_data = Some(output.clone());
                
                // Find outgoing edges
                let outgoing_edges: Vec<&Edge> = definition.edges
                    .iter()
                    .filter(|edge| edge.source == node.id)
                    .collect();
                
                // Update in MongoDB
                let executions_coll = self.mongo_client
                    .database("workflow_builder")
                    .collection("workflow_executions");
                
                executions_coll
                    .replace_one(
                        mongodb::bson::doc! { "id": execution_guard.id.clone() },
                        mongodb::bson::to_document(&*execution_guard)?,
                        None,
                    )
                    .await?;
                
                // Release lock before executing next nodes
                drop(execution_guard);
                
                // Execute next nodes
                for edge in outgoing_edges {
                    let target_node = definition.nodes
                        .iter()
                        .find(|n| n.id == edge.target)
                        .ok_or_else(|| AppError::Internal(format!("Target node not found: {}", edge.target)))?;
                    
                    // Boxed: execute_node recurses over the graph, which
                    // rustc cannot compile as an unboxed async recursion.
                    Box::pin(self.execute_node(execution.clone(), target_node, definition, Some(output.clone()))).await?;
                }
            }
            Err(e) => {
                node_state.status = ExecutionStatus::Failed;
                node_state.completed_at = Some(Utc::now());
                node_state.error = Some(e.to_string());
                
                // Update execution status to failed
                execution_guard.status = ExecutionStatus::Failed;
                execution_guard.error = Some(format!("Node '{}' failed: {}", node.id, e));
                
                // Update in MongoDB
                let executions_coll = self.mongo_client
                    .database("workflow_builder")
                    .collection("workflow_executions");
                
                executions_coll
                    .replace_one(
                        mongodb::bson::doc! { "id": execution_guard.id.clone() },
                        mongodb::bson::to_document(&*execution_guard)?,
                        None,
                    )
                    .await?;
            }
        }
        
        Ok(())
    }
    
    pub async fn get_execution(&self, execution_id: &str) -> Result<WorkflowExecution, AppError> {
        // Check active executions first
        if let Some(execution) = self.active_executions.lock().await.get(execution_id) {
            return Ok(execution.lock().await.clone());
        }
        
        // Otherwise, fetch from MongoDB
        let executions_coll = self.mongo_client
            .database("workflow_builder")
            .collection("workflow_executions");
        
        let execution = executions_coll
            .find_one(mongodb::bson::doc! { "id": execution_id }, None)
            .await?
            .ok_or_else(|| AppError::NotFound(format!("Execution not found: {}", execution_id)))?;
        
        let execution: WorkflowExecution = mongodb::bson::from_document(execution)?;
        
        Ok(execution)
    }
    
    pub async fn list_executions(&self, workflow_id: &str) -> Result<Vec<WorkflowExecution>, AppError> {
        let executions_coll = self.mongo_client
            .database("workflow_builder")
            .collection("workflow_executions");
        
        let mut cursor = executions_coll
            .find(mongodb::bson::doc! { "workflow_id": workflow_id }, None)
            .await?;

        // mongodb::Cursor is a stream, not an iterator: drive it with
        // try_next (futures::TryStreamExt) instead of Iterator::map.
        use futures::TryStreamExt;
        let mut executions = Vec::new();
        while let Some(doc) = cursor.try_next().await? {
            executions.push(mongodb::bson::from_document(doc)?);
        }

        Ok(executions)
    }
}

impl Clone for WorkflowEngine {
    fn clone(&self) -> Self {
        Self {
            mongo_client: self.mongo_client.clone(),
            element_registry: self.element_registry.clone(),
            active_executions: self.active_executions.clone(),
        }
    }
}