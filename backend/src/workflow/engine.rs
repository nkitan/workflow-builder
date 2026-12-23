use chrono::Utc;
use mongodb::options::ReplaceOptions;
use mongodb::{bson, Client as MongoClient};
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use tokio::sync::Mutex;
use uuid::Uuid;

use crate::error::AppError;
use crate::models::workflow::{
    Edge, ExecutionStatus, Node, NodeExecutionState, WorkflowDefinition, WorkflowExecution,
}; // Node/Edge used by definition methods
use crate::workflow::elements::ElementRegistry;
use crate::workflow::graph;

const DATABASE_NAME: &str = "workflow_builder";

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

    fn executions_collection(&self) -> mongodb::Collection<bson::Document> {
        self.mongo_client
            .database(DATABASE_NAME)
            .collection("workflow_executions")
    }

    fn definitions_collection(&self) -> mongodb::Collection<bson::Document> {
        self.mongo_client
            .database(DATABASE_NAME)
            .collection("workflow_definitions")
    }

    pub async fn get_definition(
        &self,
        workflow_id: &str,
    ) -> Result<Option<WorkflowDefinition>, AppError> {
        let document = self
            .definitions_collection()
            .find_one(bson::doc! { "workflowId": workflow_id }, None)
            .await?;
        match document {
            Some(document) => Ok(Some(bson::from_document(document)?)),
            None => Ok(None),
        }
    }

    pub async fn save_definition(
        &self,
        workflow_id: &str,
        nodes: Vec<Node>,
        edges: Vec<Edge>,
    ) -> Result<WorkflowDefinition, AppError> {
        let version = match self.get_definition(workflow_id).await? {
            Some(existing) => existing.version.checked_add(1).ok_or_else(|| {
                AppError::Internal("Workflow definition version overflow".to_string())
            })?,
            None => 1,
        };
        let definition = WorkflowDefinition {
            workflow_id: workflow_id.to_string(),
            nodes,
            edges,
            version,
            created_at: Utc::now(),
        };
        graph::validate_definition(&definition)?;

        let options = ReplaceOptions::builder().upsert(true).build();
        self.definitions_collection()
            .replace_one(
                bson::doc! { "workflowId": workflow_id },
                bson::to_document(&definition)?,
                options,
            )
            .await?;
        Ok(definition)
    }

    pub async fn delete_workflow_data(&self, workflow_id: &str) -> Result<(), AppError> {
        self.definitions_collection()
            .delete_one(bson::doc! { "workflowId": workflow_id }, None)
            .await?;
        self.executions_collection()
            .delete_many(bson::doc! { "workflowId": workflow_id }, None)
            .await?;
        Ok(())
    }

    pub async fn execute_workflow(
        &self,
        workflow_id: &str,
        definition: &WorkflowDefinition,
        input_data: Option<Value>,
    ) -> Result<String, AppError> {
        graph::validate_definition(definition)?;
        // Fail fast for unknown element types before creating an execution.
        for node in &definition.nodes {
            self.element_registry.get_executor(&node.node_type)?;
        }

        let execution_id = Uuid::new_v4().to_string();
        let execution = WorkflowExecution {
            id: execution_id.clone(),
            workflow_id: workflow_id.to_string(),
            status: ExecutionStatus::Running,
            started_at: Utc::now(),
            completed_at: None,
            node_states: HashMap::new(),
            input_data,
            output_data: None,
            error: None,
        };

        self.executions_collection()
            .insert_one(bson::to_document(&execution)?, None)
            .await?;

        let execution_mutex = Arc::new(Mutex::new(execution));
        self.active_executions
            .lock()
            .await
            .insert(execution_id.clone(), execution_mutex.clone());

        let engine_clone = self.clone();
        let definition_clone = definition.clone();
        let execution_id_for_log = execution_id.clone();
        tokio::spawn(async move {
            if let Err(err) = engine_clone
                .run_workflow(execution_mutex, definition_clone)
                .await
            {
                log::error!("Workflow execution {execution_id_for_log} failed: {err}");
            }
        });

        Ok(execution_id)
    }

    async fn run_workflow(
        &self,
        execution: Arc<Mutex<WorkflowExecution>>,
        definition: WorkflowDefinition,
    ) -> Result<(), AppError> {
        let result = self.execute_graph(&execution, &definition).await;

        let snapshot = {
            let mut guard = execution.lock().await;
            guard.completed_at = Some(Utc::now());
            match &result {
                Ok(output) => {
                    guard.status = ExecutionStatus::Completed;
                    guard.output_data = Some(output.clone());
                }
                Err(err) => {
                    guard.status = ExecutionStatus::Failed;
                    if guard.error.is_none() {
                        guard.error = Some(err.to_string());
                    }
                }
            }
            guard.clone()
        };

        let persist_result = self.persist_execution(&snapshot).await;
        self.active_executions.lock().await.remove(&snapshot.id);

        result?;
        persist_result?;
        Ok(())
    }

    async fn execute_graph(
        &self,
        execution: &Arc<Mutex<WorkflowExecution>>,
        definition: &WorkflowDefinition,
    ) -> Result<Value, AppError> {
        let ordered = graph::topological_order(&definition.nodes, &definition.edges)?;
        let initial_input = {
            let guard = execution.lock().await;
            guard
                .input_data
                .clone()
                .unwrap_or_else(|| serde_json::json!({}))
        };

        let mut outputs: HashMap<String, Value> = HashMap::new();
        let mut active_edges: HashSet<String> = HashSet::new();

        for node in ordered {
            let incoming: Vec<&Edge> = definition
                .edges
                .iter()
                .filter(|edge| edge.target == node.id)
                .collect();

            if !incoming.is_empty()
                && !incoming
                    .iter()
                    .any(|edge| active_edges.contains(&edge.id))
            {
                self.record_node_state(execution, &node.id, |state| {
                    state.status = ExecutionStatus::Cancelled;
                    state.completed_at = Some(Utc::now());
                })
                .await?;
                continue;
            }

            let inputs: Vec<Value> = incoming
                .iter()
                .filter(|edge| active_edges.contains(&edge.id))
                .filter_map(|edge| outputs.get(&edge.source).cloned())
                .collect();
            let input = graph::merge_inputs(
                inputs,
                if incoming.is_empty() {
                    Some(initial_input.clone())
                } else {
                    None
                },
            );

            self.record_node_state(execution, &node.id, |state| {
                state.status = ExecutionStatus::Running;
                state.started_at = Some(Utc::now());
                state.input_data = input.clone();
            })
            .await?;

            let executor = self.element_registry.get_executor(&node.node_type)?;
            match executor.execute(node, input).await {
                Ok(output) => {
                    outputs.insert(node.id.clone(), output.clone());
                    for edge in graph::select_outgoing_edges(&definition.edges, &node.id, &output)
                    {
                        active_edges.insert(edge.id.clone());
                    }
                    self.record_node_state(execution, &node.id, |state| {
                        state.status = ExecutionStatus::Completed;
                        state.completed_at = Some(Utc::now());
                        state.output_data = Some(output.clone());
                    })
                    .await?;
                }
                Err(err) => {
                    let message = format!("Node '{}' failed: {err}", node.id);
                    self.record_node_state(execution, &node.id, |state| {
                        state.status = ExecutionStatus::Failed;
                        state.completed_at = Some(Utc::now());
                        state.error = Some(err.to_string());
                    })
                    .await?;
                    {
                        let mut guard = execution.lock().await;
                        guard.error = Some(message);
                        guard.status = ExecutionStatus::Failed;
                    }
                    self.persist_current(execution).await?;
                    return Err(err);
                }
            }
        }

        Ok(build_final_output(&definition.nodes, &definition.edges, &outputs))
    }

    async fn record_node_state<F>(
        &self,
        execution: &Arc<Mutex<WorkflowExecution>>,
        node_id: &str,
        update: F,
    ) -> Result<(), AppError>
    where
        F: FnOnce(&mut NodeExecutionState),
    {
        {
            let mut guard = execution.lock().await;
            let state = guard
                .node_states
                .entry(node_id.to_string())
                .or_insert_with(|| NodeExecutionState {
                    status: ExecutionStatus::Pending,
                    started_at: None,
                    completed_at: None,
                    input_data: None,
                    output_data: None,
                    error: None,
                });
            update(state);
        }
        self.persist_current(execution).await
    }

    async fn persist_current(
        &self,
        execution: &Arc<Mutex<WorkflowExecution>>,
    ) -> Result<(), AppError> {
        let snapshot = {
            let guard = execution.lock().await;
            guard.clone()
        };
        self.persist_execution(&snapshot).await
    }

    async fn persist_execution(&self, execution: &WorkflowExecution) -> Result<(), AppError> {
        let options = ReplaceOptions::builder().upsert(true).build();
        self.executions_collection()
            .replace_one(
                bson::doc! { "id": &execution.id },
                bson::to_document(execution)?,
                options,
            )
            .await?;
        Ok(())
    }

    pub async fn get_execution(&self, execution_id: &str) -> Result<WorkflowExecution, AppError> {
        let active = self
            .active_executions
            .lock()
            .await
            .get(execution_id)
            .cloned();
        if let Some(execution) = active {
            return Ok(execution.lock().await.clone());
        }

        let document = self
            .executions_collection()
            .find_one(bson::doc! { "id": execution_id }, None)
            .await?
            .ok_or_else(|| {
                AppError::NotFound(format!("Execution not found: {execution_id}"))
            })?;

        Ok(bson::from_document(document)?)
    }

    pub async fn list_executions(
        &self,
        workflow_id: &str,
    ) -> Result<Vec<WorkflowExecution>, AppError> {
        use futures::TryStreamExt;

        let mut cursor = self
            .executions_collection()
            .find(bson::doc! { "workflowId": workflow_id }, None)
            .await?;

        let mut executions: Vec<WorkflowExecution> = Vec::new();
        while let Some(document) = cursor.try_next().await? {
            executions.push(bson::from_document(document)?);
        }
        executions.sort_by_key(|e| std::cmp::Reverse(e.started_at));
        Ok(executions)
    }
}

fn build_final_output(
    nodes: &[Node],
    edges: &[Edge],
    outputs: &HashMap<String, Value>,
) -> Value {
    let sink_outputs: Vec<(&str, &Value)> = nodes
        .iter()
        .filter(|node| !edges.iter().any(|edge| edge.source == node.id))
        .filter_map(|node| {
            outputs
                .get(&node.id)
                .map(|output| (node.id.as_str(), output))
        })
        .collect();

    match sink_outputs.as_slice() {
        [] => Value::Null,
        [(_, output)] => (*output).clone(),
        many => {
            let mut map = serde_json::Map::new();
            for (id, output) in many {
                map.insert((*id).to_string(), (*output).clone());
            }
            Value::Object(map)
        }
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
