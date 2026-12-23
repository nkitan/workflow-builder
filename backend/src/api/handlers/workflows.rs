use actix_web::{web, HttpResponse};
use chrono::Utc;
use sqlx::PgPool;
use uuid::Uuid;

use crate::api::validation::{optional_text, required_text, Pagination};
use crate::auth::AuthenticatedUser;
use crate::error::AppError;
use crate::models::workflow::{
    CreateWorkflowRequest, ExecuteWorkflowRequest, ExecuteWorkflowResponse, ExecutionStatus,
    UpdateWorkflowRequest, Workflow, WorkflowDefinition, WorkflowDefinitionRequest,
    WorkflowExecutionResponse, WorkflowResponse,
};
use crate::workflow::engine::WorkflowEngine;
use crate::workflow::graph::validate_definition;

const WORKFLOW_COLUMNS: &str =
    "id, user_id, name, description, is_active, created_at, updated_at";

pub async fn get_workflows(
    auth: AuthenticatedUser,
    pool: web::Data<PgPool>,
    query: web::Query<Pagination>,
) -> Result<HttpResponse, AppError> {
    let limit = query.limit_or_default(50, 100);
    let offset = query.offset_or_zero();
    let workflows = sqlx::query_as::<_, Workflow>(&format!(
        "SELECT {WORKFLOW_COLUMNS} FROM workflows WHERE user_id = $1 ORDER BY updated_at DESC LIMIT $2 OFFSET $3"
    ))
    .bind(auth.user_id)
    .bind(limit)
    .bind(offset)
    .fetch_all(pool.get_ref())
    .await?;

    let response: Vec<WorkflowResponse> = workflows.into_iter().map(WorkflowResponse::from).collect();
    Ok(HttpResponse::Ok().json(response))
}

pub async fn create_workflow(
    auth: AuthenticatedUser,
    pool: web::Data<PgPool>,
    engine: web::Data<WorkflowEngine>,
    payload: web::Json<CreateWorkflowRequest>,
) -> Result<HttpResponse, AppError> {
    let name = required_text("Workflow name", &payload.name, 200)?;
    let description = optional_text("Description", payload.description.clone(), 2000)?;

    if let Some(definition) = &payload.definition {
        let candidate = WorkflowDefinition {
            workflow_id: String::new(),
            nodes: definition.nodes.clone(),
            edges: definition.edges.clone(),
            version: 1,
            created_at: Utc::now(),
        };
        validate_definition(&candidate)?;
    }

    let workflow = sqlx::query_as::<_, Workflow>(&format!(
        r#"
        INSERT INTO workflows (user_id, name, description, is_active)
        VALUES ($1, $2, $3, true)
        RETURNING {WORKFLOW_COLUMNS}
        "#
    ))
    .bind(auth.user_id)
    .bind(&name)
    .bind(&description)
    .fetch_one(pool.get_ref())
    .await?;

    let saved_definition = if let Some(definition) = payload.definition.clone() {
        match engine
            .save_definition(&workflow.id.to_string(), definition.nodes, definition.edges)
            .await
        {
            Ok(saved) => Some(saved),
            Err(err) => {
                // Roll back the created workflow row to avoid a dangling empty workflow.
                let _ = sqlx::query("DELETE FROM workflows WHERE id = $1")
                    .bind(workflow.id)
                    .execute(pool.get_ref())
                    .await;
                return Err(err);
            }
        }
    } else {
        None
    };

    let mut response = WorkflowResponse::from(workflow);
    response.definition = saved_definition;
    Ok(HttpResponse::Created().json(response))
}

pub async fn get_workflow(
    auth: AuthenticatedUser,
    pool: web::Data<PgPool>,
    engine: web::Data<WorkflowEngine>,
    id: web::Path<Uuid>,
) -> Result<HttpResponse, AppError> {
    let workflow = fetch_owned_workflow(pool.get_ref(), id.into_inner(), &auth).await?;
    let definition = engine.get_definition(&workflow.id.to_string()).await?;
    let mut response = WorkflowResponse::from(workflow);
    response.definition = definition;
    Ok(HttpResponse::Ok().json(response))
}

pub async fn update_workflow(
    auth: AuthenticatedUser,
    pool: web::Data<PgPool>,
    engine: web::Data<WorkflowEngine>,
    id: web::Path<Uuid>,
    payload: web::Json<UpdateWorkflowRequest>,
) -> Result<HttpResponse, AppError> {
    let workflow_id = id.into_inner();
    let current = fetch_owned_workflow(pool.get_ref(), workflow_id, &auth).await?;

    let name = match &payload.name {
        Some(value) => required_text("Workflow name", value, 200)?,
        None => current.name,
    };
    let description = match &payload.description {
        Some(value) => optional_text("Description", Some(value.clone()), 2000)?,
        None => current.description,
    };
    let is_active = payload.is_active.unwrap_or(current.is_active);

    let workflow = sqlx::query_as::<_, Workflow>(&format!(
        r#"
        UPDATE workflows
        SET name = $1, description = $2, is_active = $3, updated_at = NOW()
        WHERE id = $4
        RETURNING {WORKFLOW_COLUMNS}
        "#
    ))
    .bind(&name)
    .bind(&description)
    .bind(is_active)
    .bind(workflow_id)
    .fetch_one(pool.get_ref())
    .await?;

    let definition = engine.get_definition(&workflow_id.to_string()).await?;
    let mut response = WorkflowResponse::from(workflow);
    response.definition = definition;
    Ok(HttpResponse::Ok().json(response))
}

pub async fn delete_workflow(
    auth: AuthenticatedUser,
    pool: web::Data<PgPool>,
    engine: web::Data<WorkflowEngine>,
    id: web::Path<Uuid>,
) -> Result<HttpResponse, AppError> {
    let workflow_id = id.into_inner();
    let result = sqlx::query(
        "DELETE FROM workflows WHERE id = $1 AND (user_id = $2 OR $3)",
    )
    .bind(workflow_id)
    .bind(auth.user_id)
    .bind(auth.is_admin)
    .execute(pool.get_ref())
    .await?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound("Workflow not found".to_string()));
    }

    if let Err(err) = engine.delete_workflow_data(&workflow_id.to_string()).await {
        log::warn!("Failed to remove workflow documents for {workflow_id}: {err}");
    }

    Ok(HttpResponse::NoContent().finish())
}

pub async fn get_workflow_definition(
    auth: AuthenticatedUser,
    pool: web::Data<PgPool>,
    engine: web::Data<WorkflowEngine>,
    id: web::Path<Uuid>,
) -> Result<HttpResponse, AppError> {
    let workflow = fetch_owned_workflow(pool.get_ref(), id.into_inner(), &auth).await?;
    let definition = engine
        .get_definition(&workflow.id.to_string())
        .await?
        .ok_or_else(|| AppError::NotFound("Workflow definition not found".to_string()))?;
    Ok(HttpResponse::Ok().json(definition))
}

pub async fn update_workflow_definition(
    auth: AuthenticatedUser,
    pool: web::Data<PgPool>,
    engine: web::Data<WorkflowEngine>,
    id: web::Path<Uuid>,
    payload: web::Json<WorkflowDefinitionRequest>,
) -> Result<HttpResponse, AppError> {
    let workflow = fetch_owned_workflow(pool.get_ref(), id.into_inner(), &auth).await?;
    let definition = engine
        .save_definition(
            &workflow.id.to_string(),
            payload.nodes.clone(),
            payload.edges.clone(),
        )
        .await?;
    Ok(HttpResponse::Ok().json(definition))
}

pub async fn execute_workflow(
    auth: AuthenticatedUser,
    pool: web::Data<PgPool>,
    engine: web::Data<WorkflowEngine>,
    id: web::Path<Uuid>,
    payload: web::Json<ExecuteWorkflowRequest>,
) -> Result<HttpResponse, AppError> {
    let workflow = fetch_owned_workflow(pool.get_ref(), id.into_inner(), &auth).await?;
    let definition = engine
        .get_definition(&workflow.id.to_string())
        .await?
        .ok_or_else(|| AppError::BadRequest("Workflow has no definition to execute".to_string()))?;

    let execution_id = engine
        .execute_workflow(
            &workflow.id.to_string(),
            &definition,
            payload.input_data.clone(),
        )
        .await?;

    Ok(HttpResponse::Accepted().json(ExecuteWorkflowResponse {
        execution_id,
        workflow_id: workflow.id.to_string(),
        status: ExecutionStatus::Running,
    }))
}

pub async fn get_workflow_executions(
    auth: AuthenticatedUser,
    pool: web::Data<PgPool>,
    engine: web::Data<WorkflowEngine>,
    id: web::Path<Uuid>,
) -> Result<HttpResponse, AppError> {
    let workflow = fetch_owned_workflow(pool.get_ref(), id.into_inner(), &auth).await?;
    let executions = engine.list_executions(&workflow.id.to_string()).await?;
    let response: Vec<WorkflowExecutionResponse> = executions
        .into_iter()
        .map(WorkflowExecutionResponse::from)
        .collect();
    Ok(HttpResponse::Ok().json(response))
}

pub async fn get_workflow_execution(
    auth: AuthenticatedUser,
    pool: web::Data<PgPool>,
    engine: web::Data<WorkflowEngine>,
    ids: web::Path<(Uuid, String)>,
) -> Result<HttpResponse, AppError> {
    let (workflow_id, execution_id) = ids.into_inner();
    let workflow = fetch_owned_workflow(pool.get_ref(), workflow_id, &auth).await?;
    let execution = engine.get_execution(&execution_id).await?;
    if execution.workflow_id != workflow.id.to_string() {
        return Err(AppError::NotFound("Execution not found".to_string()));
    }
    Ok(HttpResponse::Ok().json(WorkflowExecutionResponse::from(execution)))
}

async fn fetch_owned_workflow(
    pool: &PgPool,
    workflow_id: Uuid,
    auth: &AuthenticatedUser,
) -> Result<Workflow, AppError> {
    sqlx::query_as::<_, Workflow>(&format!(
        "SELECT {WORKFLOW_COLUMNS} FROM workflows WHERE id = $1 AND (user_id = $2 OR $3)"
    ))
    .bind(workflow_id)
    .bind(auth.user_id)
    .bind(auth.is_admin)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::NotFound("Workflow not found".to_string()))
}
