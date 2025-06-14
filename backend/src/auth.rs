use crate::config::AppConfig;
use crate::error::AppError;
use crate::models::user::User;
use actix_web::dev::ServiceRequest;
use actix_web::{http::header, Error, HttpMessage};
use argon2::{
    password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};
use chrono::{Duration, Utc};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, TokenData, Validation};
use serde::{Deserialize, Serialize};
use sqlx::types::uuid::Uuid;
use std::future::{ready, Ready};

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,        // Subject (user ID)
    pub email: String,      // User email
    pub is_admin: bool,     // Admin status
    pub exp: i64,           // Expiration time
    pub iat: i64,           // Issued at
}

pub fn hash_password(password: &str) -> Result<String, AppError> {
    let salt = SaltString::generate(&mut OsRng);
    let argon2 = Argon2::default();
    
    argon2
        .hash_password(password.as_bytes(), &salt)
        .map(|hash| hash.to_string())
        .map_err(|e| AppError::Internal(format!("Failed to hash password: {}", e)))
}

pub fn verify_password(password: &str, hash: &str) -> Result<bool, AppError> {
    let parsed_hash = PasswordHash::new(hash)
        .map_err(|e| AppError::Internal(format!("Failed to parse password hash: {}", e)))?;
    
    Ok(Argon2::default()
        .verify_password(password.as_bytes(), &parsed_hash)
        .is_ok())
}

pub fn generate_jwt(user: &User, config: &AppConfig) -> Result<String, AppError> {
    let now = Utc::now();
    let expiration = now + Duration::seconds(config.auth.token_expiration);
    
    let claims = Claims {
        sub: user.id.to_string(),
        email: user.email.clone(),
        is_admin: user.is_admin,
        exp: expiration.timestamp(),
        iat: now.timestamp(),
    };
    
    encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(config.auth.jwt_secret.as_bytes()),
    )
    .map_err(|e| AppError::Internal(format!("Failed to generate JWT: {}", e)))
}

pub fn validate_jwt(token: &str, config: &AppConfig) -> Result<TokenData<Claims>, AppError> {
    decode::<Claims>(
        token,
        &DecodingKey::from_secret(config.auth.jwt_secret.as_bytes()),
        &Validation::default(),
    )
    .map_err(|e| AppError::Auth(format!("Invalid token: {}", e)))
}

pub fn extract_token_from_request(req: &ServiceRequest) -> Result<String, AppError> {
    let auth_header = req
        .headers()
        .get(header::AUTHORIZATION)
        .ok_or_else(|| AppError::Auth("Missing Authorization header".to_string()))?;
    
    let auth_str = auth_header
        .to_str()
        .map_err(|_| AppError::Auth("Invalid Authorization header".to_string()))?;
    
    if !auth_str.starts_with("Bearer ") {
        return Err(AppError::Auth("Invalid Authorization header format".to_string()));
    }
    
    Ok(auth_str[7..].to_string())
}

pub async fn validate_request(req: ServiceRequest, config: &AppConfig) -> Result<ServiceRequest, Error> {
    let token = extract_token_from_request(&req)?;
    let claims = validate_jwt(&token, config)?;
    
    // Store user ID in request extensions for later use
    let user_id = Uuid::parse_str(&claims.claims.sub)
        .map_err(|_| AppError::Auth("Invalid user ID in token".to_string()))?;
    
    req.extensions_mut().insert(user_id);
    
    Ok(req)
}

// Middleware factory for authentication
pub fn auth_middleware(
    config: AppConfig,
) -> impl Fn(ServiceRequest) -> Ready<Result<ServiceRequest, Error>> + Clone {
    move |req: ServiceRequest| {
        let config = config.clone();
        ready(validate_request(req, &config))
    }
}