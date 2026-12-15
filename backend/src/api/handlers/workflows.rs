//! Stub handlers: the routes in `crate::api::routes` were declared, but the
//! handler modules were never written. These return 501-style errors
//! (AppError::ExternalService) instead of inventing business logic, so the
//! crate compiles and the missing surface is explicit.
use actix_web::{web, HttpResponse};
use sqlx::PgPool;
use uuid::Uuid;

use crate::error::AppError;

fn not_implemented(what: &str) -> AppError {
    AppError::ExternalService(format!("not implemented: {what}"))
}

pub async fn get_workflows(_pool: web::Data<PgPool>) -> Result<HttpResponse, AppError> {
    Err(not_implemented("list workflows"))
}

pub async fn create_workflow(_pool: web::Data<PgPool>) -> Result<HttpResponse, AppError> {
    Err(not_implemented("create workflow"))
}

pub async fn get_workflow(_pool: web::Data<PgPool>, _id: web::Path<Uuid>) -> Result<HttpResponse, AppError> {
    Err(not_implemented("get workflow"))
}

pub async fn update_workflow(_pool: web::Data<PgPool>, _id: web::Path<Uuid>) -> Result<HttpResponse, AppError> {
    Err(not_implemented("update workflow"))
}

pub async fn delete_workflow(_pool: web::Data<PgPool>, _id: web::Path<Uuid>) -> Result<HttpResponse, AppError> {
    Err(not_implemented("delete workflow"))
}

pub async fn get_workflow_definition(_pool: web::Data<PgPool>, _id: web::Path<Uuid>) -> Result<HttpResponse, AppError> {
    Err(not_implemented("get workflow definition"))
}

pub async fn update_workflow_definition(_pool: web::Data<PgPool>, _id: web::Path<Uuid>) -> Result<HttpResponse, AppError> {
    Err(not_implemented("update workflow definition"))
}

pub async fn execute_workflow(_pool: web::Data<PgPool>, _id: web::Path<Uuid>) -> Result<HttpResponse, AppError> {
    Err(not_implemented("execute workflow"))
}

pub async fn get_workflow_executions(_pool: web::Data<PgPool>, _id: web::Path<Uuid>) -> Result<HttpResponse, AppError> {
    Err(not_implemented("list workflow executions"))
}

pub async fn get_workflow_execution(_pool: web::Data<PgPool>, _ids: web::Path<(Uuid, String)>) -> Result<HttpResponse, AppError> {
    Err(not_implemented("get workflow execution"))
}

