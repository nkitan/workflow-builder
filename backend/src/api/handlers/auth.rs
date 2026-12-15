use actix_web::{web, HttpMessage, HttpRequest, HttpResponse};
use sqlx::PgPool;
use uuid::Uuid;

use crate::auth::{generate_jwt, hash_password, verify_password};
use crate::config::AppConfig;
use crate::error::AppError;
use crate::models::user::{CreateUserRequest, LoginRequest, LoginResponse, User, UserResponse};

pub async fn register(
    pool: web::Data<PgPool>,
    config: web::Data<AppConfig>,
    user_data: web::Json<CreateUserRequest>,
) -> Result<HttpResponse, AppError> {
    // Check if user already exists
    // Runtime query instead of the compile-time sqlx macro: the macro needs
    // a live DATABASE_URL (or an offline .sqlx cache, which this repo lacks).
    let existing_user = sqlx::query("SELECT id FROM users WHERE email = $1")
        .bind(&user_data.email)
        .fetch_optional(pool.get_ref())
        .await?;

    if existing_user.is_some() {
        return Err(AppError::BadRequest("User with this email already exists".to_string()));
    }

    // Hash password
    let password_hash = hash_password(&user_data.password)?;

    // Create new user
    let user = sqlx::query_as::<_, User>(
        r#"
        INSERT INTO users (email, password_hash, first_name, last_name, is_active, is_admin)
        VALUES ($1, $2, $3, $4, true, false)
        RETURNING id, email, password_hash, first_name, last_name, is_active, is_admin, created_at, updated_at
        "#,
    )
    .bind(&user_data.email)
    .bind(&password_hash)
    .bind(&user_data.first_name)
    .bind(&user_data.last_name)
    .fetch_one(pool.get_ref())
    .await?;

    // Generate JWT
    let token = generate_jwt(&user, config.get_ref())?;

    // Return user data and token
    let user_response = UserResponse::from(user);
    let response = LoginResponse {
        token,
        user: user_response,
    };

    Ok(HttpResponse::Created().json(response))
}

pub async fn login(
    pool: web::Data<PgPool>,
    config: web::Data<AppConfig>,
    login_data: web::Json<LoginRequest>,
) -> Result<HttpResponse, AppError> {
    // Find user by email
    let user = sqlx::query_as::<_, User>("SELECT * FROM users WHERE email = $1")
        .bind(&login_data.email)
        .fetch_optional(pool.get_ref())
        .await?
    .ok_or_else(|| AppError::Auth("Invalid email or password".to_string()))?;

    // Verify password
    let is_valid = verify_password(&login_data.password, &user.password_hash)?;
    if !is_valid {
        return Err(AppError::Auth("Invalid email or password".to_string()));
    }

    // Check if user is active
    if !user.is_active {
        return Err(AppError::Auth("User account is inactive".to_string()));
    }

    // Generate JWT
    let token = generate_jwt(&user, config.get_ref())?;

    // Return user data and token
    let user_response = UserResponse::from(user);
    let response = LoginResponse {
        token,
        user: user_response,
    };

    Ok(HttpResponse::Ok().json(response))
}

pub async fn me(
    req: HttpRequest,
    pool: web::Data<PgPool>,
) -> Result<HttpResponse, AppError> {
    // Get user ID from request extensions (set by auth middleware)
    let user_id = req
        .extensions()
        .get::<Uuid>()
        .cloned()
        .ok_or_else(|| AppError::Auth("User not authenticated".to_string()))?;

    // Get user data
    let user = sqlx::query_as::<_, User>("SELECT * FROM users WHERE id = $1")
        .bind(user_id)
        .fetch_optional(pool.get_ref())
        .await?
    .ok_or_else(|| AppError::NotFound("User not found".to_string()))?;

    // Return user data
    let user_response = UserResponse::from(user);
    Ok(HttpResponse::Ok().json(user_response))
}