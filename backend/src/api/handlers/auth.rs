use actix_web::{web, HttpResponse};
use sqlx::PgPool;
use uuid::Uuid;

use crate::api::validation::{map_unique_violation, optional_text};
use crate::auth::{
    generate_jwt, hash_password, normalize_email, validate_email, validate_password,
    verify_dummy_password, verify_password, AuthenticatedUser, MAX_PASSWORD_LEN,
};
use crate::config::AppConfig;
use crate::error::AppError;
use crate::models::user::{CreateUserRequest, LoginRequest, LoginResponse, User, UserResponse};

const INVALID_CREDENTIALS: &str = "Invalid email or password";

pub async fn register(
    pool: web::Data<PgPool>,
    config: web::Data<AppConfig>,
    user_data: web::Json<CreateUserRequest>,
) -> Result<HttpResponse, AppError> {
    let email = normalize_email(&user_data.email);
    validate_email(&email)?;
    validate_password(&user_data.password)?;
    let first_name = optional_text("First name", user_data.first_name.clone(), 100)?;
    let last_name = optional_text("Last name", user_data.last_name.clone(), 100)?;

    let existing_user = sqlx::query_scalar::<_, Uuid>("SELECT id FROM users WHERE email = $1")
        .bind(&email)
        .fetch_optional(pool.get_ref())
        .await?;

    if existing_user.is_some() {
        return Err(AppError::Conflict(
            "An account with this email already exists".to_string(),
        ));
    }

    let password_hash = hash_password(&user_data.password)?;

    let user = sqlx::query_as::<_, User>(
        r#"
        INSERT INTO users (email, password_hash, first_name, last_name, is_active, is_admin)
        VALUES ($1, $2, $3, $4, true, false)
        RETURNING id, email, password_hash, first_name, last_name, is_active, is_admin, created_at, updated_at
        "#,
    )
    .bind(&email)
    .bind(&password_hash)
    .bind(&first_name)
    .bind(&last_name)
    .fetch_one(pool.get_ref())
    .await
    .map_err(|err| map_unique_violation(err, "An account with this email already exists"))?;

    let token = generate_jwt(&user, config.get_ref())?;

    Ok(HttpResponse::Created().json(LoginResponse {
        token,
        user: UserResponse::from(user),
    }))
}

pub async fn login(
    pool: web::Data<PgPool>,
    config: web::Data<AppConfig>,
    login_data: web::Json<LoginRequest>,
) -> Result<HttpResponse, AppError> {
    let email = normalize_email(&login_data.email);
    if validate_email(&email).is_err() || login_data.password.len() > MAX_PASSWORD_LEN {
        verify_dummy_password(&login_data.password);
        return Err(AppError::Auth(INVALID_CREDENTIALS.to_string()));
    }

    let user = sqlx::query_as::<_, User>(
        r#"
        SELECT id, email, password_hash, first_name, last_name, is_active, is_admin, created_at, updated_at
        FROM users
        WHERE email = $1
        "#,
    )
    .bind(&email)
    .fetch_optional(pool.get_ref())
    .await?;

    let Some(user) = user else {
        verify_dummy_password(&login_data.password);
        return Err(AppError::Auth(INVALID_CREDENTIALS.to_string()));
    };

    if !verify_password(&login_data.password, &user.password_hash)? {
        return Err(AppError::Auth(INVALID_CREDENTIALS.to_string()));
    }

    if !user.is_active {
        return Err(AppError::Auth("User account is inactive".to_string()));
    }

    let token = generate_jwt(&user, config.get_ref())?;

    Ok(HttpResponse::Ok().json(LoginResponse {
        token,
        user: UserResponse::from(user),
    }))
}

pub async fn me(
    auth: AuthenticatedUser,
    pool: web::Data<PgPool>,
) -> Result<HttpResponse, AppError> {
    let user = sqlx::query_as::<_, User>(
        r#"
        SELECT id, email, password_hash, first_name, last_name, is_active, is_admin, created_at, updated_at
        FROM users
        WHERE id = $1
        "#,
    )
    .bind(auth.user_id)
    .fetch_optional(pool.get_ref())
    .await?
    .ok_or_else(|| AppError::Auth("User account no longer exists".to_string()))?;

    if !user.is_active {
        return Err(AppError::Auth("User account is inactive".to_string()));
    }

    Ok(HttpResponse::Ok().json(UserResponse::from(user)))
}
