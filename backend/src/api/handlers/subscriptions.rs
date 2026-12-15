//! Stub handlers: the routes in `crate::api::routes` were declared, but the
//! handler modules were never written. These return 501-style errors
//! (AppError::ExternalService) instead of inventing business logic, so the
//! crate compiles and the missing surface is explicit.
use actix_web::{web, HttpResponse};
use sqlx::PgPool;

use crate::error::AppError;

fn not_implemented(what: &str) -> AppError {
    AppError::ExternalService(format!("not implemented: {what}"))
}

pub async fn get_subscription(_pool: web::Data<PgPool>) -> Result<HttpResponse, AppError> {
    Err(not_implemented("get subscription"))
}

pub async fn create_subscription(_pool: web::Data<PgPool>) -> Result<HttpResponse, AppError> {
    Err(not_implemented("create subscription"))
}

pub async fn update_subscription(_pool: web::Data<PgPool>) -> Result<HttpResponse, AppError> {
    Err(not_implemented("update subscription"))
}

pub async fn get_plans(_pool: web::Data<PgPool>) -> Result<HttpResponse, AppError> {
    Err(not_implemented("list plans"))
}

