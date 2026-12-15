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

pub async fn get_users(_pool: web::Data<PgPool>) -> Result<HttpResponse, AppError> {
    Err(not_implemented("list users"))
}

pub async fn get_user(_pool: web::Data<PgPool>, _id: web::Path<Uuid>) -> Result<HttpResponse, AppError> {
    Err(not_implemented("get user"))
}

pub async fn update_user(_pool: web::Data<PgPool>, _id: web::Path<Uuid>) -> Result<HttpResponse, AppError> {
    Err(not_implemented("update user"))
}

pub async fn delete_user(_pool: web::Data<PgPool>, _id: web::Path<Uuid>) -> Result<HttpResponse, AppError> {
    Err(not_implemented("delete user"))
}

