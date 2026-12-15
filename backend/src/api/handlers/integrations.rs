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

pub async fn get_integrations(_pool: web::Data<PgPool>) -> Result<HttpResponse, AppError> {
    Err(not_implemented("list integrations"))
}

pub async fn create_integration(_pool: web::Data<PgPool>) -> Result<HttpResponse, AppError> {
    Err(not_implemented("create integration"))
}

pub async fn get_integration(_pool: web::Data<PgPool>, _id: web::Path<Uuid>) -> Result<HttpResponse, AppError> {
    Err(not_implemented("get integration"))
}

pub async fn update_integration(_pool: web::Data<PgPool>, _id: web::Path<Uuid>) -> Result<HttpResponse, AppError> {
    Err(not_implemented("update integration"))
}

pub async fn delete_integration(_pool: web::Data<PgPool>, _id: web::Path<Uuid>) -> Result<HttpResponse, AppError> {
    Err(not_implemented("delete integration"))
}

pub async fn get_integration_elements(_pool: web::Data<PgPool>) -> Result<HttpResponse, AppError> {
    Err(not_implemented("list integration elements"))
}

