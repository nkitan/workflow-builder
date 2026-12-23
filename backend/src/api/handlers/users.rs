use actix_web::{web, HttpResponse};
use sqlx::PgPool;
use uuid::Uuid;

use crate::api::validation::{map_unique_violation, optional_text, Pagination};
use crate::auth::{
    normalize_email, validate_email, AuthenticatedUser,
};
use crate::error::AppError;
use crate::models::user::{UpdateUserRequest, User, UserResponse};

const USER_COLUMNS: &str =
    "id, email, password_hash, first_name, last_name, is_active, is_admin, created_at, updated_at";

pub async fn get_users(
    auth: AuthenticatedUser,
    pool: web::Data<PgPool>,
    query: web::Query<Pagination>,
) -> Result<HttpResponse, AppError> {
    auth.require_admin()?;
    let limit = query.limit_or_default(50, 100);
    let offset = query.offset_or_zero();

    let users = sqlx::query_as::<_, User>(&format!(
        "SELECT {USER_COLUMNS} FROM users ORDER BY created_at DESC LIMIT $1 OFFSET $2"
    ))
    .bind(limit)
    .bind(offset)
    .fetch_all(pool.get_ref())
    .await?;

    let response: Vec<UserResponse> = users.into_iter().map(UserResponse::from).collect();
    Ok(HttpResponse::Ok().json(response))
}

pub async fn get_user(
    auth: AuthenticatedUser,
    pool: web::Data<PgPool>,
    id: web::Path<Uuid>,
) -> Result<HttpResponse, AppError> {
    let user_id = id.into_inner();
    auth.require_self_or_admin(user_id)?;

    let user = fetch_user(pool.get_ref(), user_id).await?;
    Ok(HttpResponse::Ok().json(UserResponse::from(user)))
}

pub async fn update_user(
    auth: AuthenticatedUser,
    pool: web::Data<PgPool>,
    id: web::Path<Uuid>,
    payload: web::Json<UpdateUserRequest>,
) -> Result<HttpResponse, AppError> {
    let user_id = id.into_inner();
    auth.require_self_or_admin(user_id)?;

    let current = fetch_user(pool.get_ref(), user_id).await?;

    let email = match &payload.email {
        Some(raw) => {
            let normalized = normalize_email(raw);
            validate_email(&normalized)?;
            normalized
        }
        None => current.email,
    };
    let first_name = match &payload.first_name {
        Some(raw) => optional_text("First name", Some(raw.clone()), 100)?,
        None => current.first_name,
    };
    let last_name = match &payload.last_name {
        Some(raw) => optional_text("Last name", Some(raw.clone()), 100)?,
        None => current.last_name,
    };
    let is_active = match payload.is_active {
        Some(value) => {
            if value != current.is_active && !auth.is_admin && auth.user_id != user_id {
                return Err(AppError::Forbidden(
                    "Only administrators can change account status".to_string(),
                ));
            }
            value
        }
        None => current.is_active,
    };

    let user = sqlx::query_as::<_, User>(&format!(
        r#"
        UPDATE users
        SET email = $1, first_name = $2, last_name = $3, is_active = $4, updated_at = NOW()
        WHERE id = $5
        RETURNING {USER_COLUMNS}
        "#
    ))
    .bind(&email)
    .bind(&first_name)
    .bind(&last_name)
    .bind(is_active)
    .bind(user_id)
    .fetch_one(pool.get_ref())
    .await
    .map_err(|err| map_unique_violation(err, "An account with this email already exists"))?;

    Ok(HttpResponse::Ok().json(UserResponse::from(user)))
}

pub async fn delete_user(
    auth: AuthenticatedUser,
    pool: web::Data<PgPool>,
    id: web::Path<Uuid>,
) -> Result<HttpResponse, AppError> {
    let user_id = id.into_inner();
    auth.require_self_or_admin(user_id)?;

    let result = sqlx::query("DELETE FROM users WHERE id = $1")
        .bind(user_id)
        .execute(pool.get_ref())
        .await?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound("User not found".to_string()));
    }

    Ok(HttpResponse::NoContent().finish())
}

async fn fetch_user(pool: &PgPool, user_id: Uuid) -> Result<User, AppError> {
    sqlx::query_as::<_, User>(&format!(
        "SELECT {USER_COLUMNS} FROM users WHERE id = $1"
    ))
    .bind(user_id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::NotFound("User not found".to_string()))
}
