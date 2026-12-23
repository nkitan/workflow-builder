use crate::config::AppConfig;
use crate::error::AppError;
use crate::models::user::User;
use actix_web::dev::Payload;
use actix_web::{http::header, web, FromRequest, HttpRequest};
use argon2::{
    password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};
use chrono::{Duration, Utc};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, TokenData, Validation};
use serde::{Deserialize, Serialize};
use sqlx::types::uuid::Uuid;
use std::future::{ready, Ready};
use std::sync::OnceLock;

/// Minimum accepted password length for new accounts.
pub const MIN_PASSWORD_LEN: usize = 8;
/// Maximum accepted password length (bounds Argon2 work per request).
pub const MAX_PASSWORD_LEN: usize = 128;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Claims {
    /// Subject (user ID).
    pub sub: String,
    pub email: String,
    pub is_admin: bool,
    /// Expiration time (Unix seconds).
    pub exp: i64,
    /// Issued-at time (Unix seconds).
    pub iat: i64,
}

/// Authenticated caller extracted from a signed `Authorization: Bearer` token.
#[derive(Debug, Clone, Copy)]
pub struct AuthenticatedUser {
    pub user_id: Uuid,
    pub is_admin: bool,
}

impl AuthenticatedUser {
    pub fn require_admin(&self) -> Result<(), AppError> {
        if self.is_admin {
            Ok(())
        } else {
            Err(AppError::Forbidden(
                "Administrator privileges are required".to_string(),
            ))
        }
    }

    pub fn require_self_or_admin(&self, user_id: Uuid) -> Result<(), AppError> {
        if self.is_admin || self.user_id == user_id {
            Ok(())
        } else {
            Err(AppError::Forbidden(
                "You do not have access to this resource".to_string(),
            ))
        }
    }
}

impl FromRequest for AuthenticatedUser {
    type Error = AppError;
    type Future = Ready<Result<Self, Self::Error>>;

    fn from_request(req: &HttpRequest, _payload: &mut Payload) -> Self::Future {
        ready(authenticate_request(req))
    }
}

fn authenticate_request(req: &HttpRequest) -> Result<AuthenticatedUser, AppError> {
    let config = req
        .app_data::<web::Data<AppConfig>>()
        .ok_or_else(|| AppError::Internal("Application configuration is unavailable".to_string()))?;
    let token = extract_token_from_headers(req.headers())?;
    let token_data = validate_jwt(&token, config.get_ref())?;
    let user_id = Uuid::parse_str(&token_data.claims.sub)
        .map_err(|_| AppError::Auth("Invalid user ID in token".to_string()))?;

    Ok(AuthenticatedUser {
        user_id,
        is_admin: token_data.claims.is_admin,
    })
}

pub fn hash_password(password: &str) -> Result<String, AppError> {
    let salt = SaltString::generate(&mut OsRng);
    Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map(|hash| hash.to_string())
        .map_err(|_| AppError::Internal("Failed to hash password".to_string()))
}

pub fn verify_password(password: &str, hash: &str) -> Result<bool, AppError> {
    let parsed_hash = PasswordHash::new(hash)
        .map_err(|_| AppError::Internal("Stored password hash is invalid".to_string()))?;

    Ok(Argon2::default()
        .verify_password(password.as_bytes(), &parsed_hash)
        .is_ok())
}

/// Perform a dummy Argon2 verification so failed logins for unknown accounts
/// take roughly the same time as failed logins for existing accounts.
pub fn verify_dummy_password(password: &str) {
    static DUMMY_HASH: OnceLock<String> = OnceLock::new();
    let hash = DUMMY_HASH.get_or_init(|| {
        hash_password("not-a-real-user-password").unwrap_or_default()
    });
    let _ = verify_password(password, hash);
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
    .map_err(|_| AppError::Internal("Failed to generate authentication token".to_string()))
}

pub fn validate_jwt(token: &str, config: &AppConfig) -> Result<TokenData<Claims>, AppError> {
    decode::<Claims>(
        token,
        &DecodingKey::from_secret(config.auth.jwt_secret.as_bytes()),
        &Validation::default(),
    )
    .map_err(|_| AppError::Auth("Invalid or expired token".to_string()))
}

fn extract_token_from_headers(
    headers: &header::HeaderMap,
) -> Result<String, AppError> {
    let auth_header = headers
        .get(header::AUTHORIZATION)
        .ok_or_else(|| AppError::Auth("Missing Authorization header".to_string()))?;

    let auth_str = auth_header
        .to_str()
        .map_err(|_| AppError::Auth("Invalid Authorization header".to_string()))?;

    let token = auth_str
        .strip_prefix("Bearer ")
        .ok_or_else(|| AppError::Auth("Authorization header must use the Bearer scheme".to_string()))?
        .trim();

    if token.is_empty() {
        return Err(AppError::Auth("Bearer token must not be empty".to_string()));
    }

    Ok(token.to_string())
}

/// Normalize an email address for storage and lookup.
pub fn normalize_email(email: &str) -> String {
    email.trim().to_ascii_lowercase()
}

/// Validate a normalized email address without pulling in a regex dependency.
pub fn validate_email(email: &str) -> Result<(), AppError> {
    if email.is_empty() || email.len() > 254 {
        return Err(AppError::Validation(
            "Email must be between 1 and 254 characters".to_string(),
        ));
    }
    if email.chars().any(char::is_whitespace) {
        return Err(AppError::Validation(
            "Email must not contain whitespace".to_string(),
        ));
    }
    let mut parts = email.split('@');
    let local = parts.next().unwrap_or_default();
    let domain = parts.next().unwrap_or_default();
    if parts.next().is_some()
        || local.is_empty()
        || local.len() > 64
        || domain.is_empty()
        || !domain.contains('.')
        || domain.starts_with('.')
        || domain.ends_with('.')
    {
        return Err(AppError::Validation("Invalid email address".to_string()));
    }
    Ok(())
}

pub fn validate_password(password: &str) -> Result<(), AppError> {
    let len = password.chars().count();
    if len < MIN_PASSWORD_LEN {
        return Err(AppError::Validation(format!(
            "Password must be at least {MIN_PASSWORD_LEN} characters long"
        )));
    }
    if len > MAX_PASSWORD_LEN {
        return Err(AppError::Validation(format!(
            "Password must be at most {MAX_PASSWORD_LEN} characters long"
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{AuthConfig, DatabaseConfig, S3Config, ServerConfig};
    use chrono::Utc;

    fn test_config() -> AppConfig {
        AppConfig {
            server: ServerConfig {
                host: "127.0.0.1".to_string(),
                port: 8080,
                frontend_url: "http://localhost:3000".to_string(),
            },
            database: DatabaseConfig {
                postgres_url: "postgres://localhost/db".to_string(),
                mongodb_url: "mongodb://localhost:27017".to_string(),
                redis_url: "redis://localhost:6379".to_string(),
            },
            s3: S3Config {
                endpoint: "http://localhost:9000".to_string(),
                region: "us-east-1".to_string(),
                bucket: "workflow-builder".to_string(),
                access_key: "key".to_string(),
                secret_key: "secret".to_string(),
            },
            auth: AuthConfig {
                jwt_secret: "test-secret-that-is-long-enough-123".to_string(),
                token_expiration: 3600,
            },
        }
    }

    fn test_user() -> User {
        let now = Utc::now();
        User {
            id: Uuid::new_v4(),
            email: "user@example.com".to_string(),
            password_hash: String::new(),
            first_name: None,
            last_name: None,
            is_active: true,
            is_admin: false,
            created_at: now,
            updated_at: now,
        }
    }

    #[test]
    fn hashes_and_verifies_passwords() {
        let hash = hash_password("correct horse battery").unwrap();
        assert_ne!(hash, "correct horse battery");
        assert!(verify_password("correct horse battery", &hash).unwrap());
        assert!(!verify_password("wrong password", &hash).unwrap());
    }

    #[test]
    fn hash_is_salted() {
        let first = hash_password("same-password").unwrap();
        let second = hash_password("same-password").unwrap();
        assert_ne!(first, second);
    }

    #[test]
    fn malformed_hash_returns_internal_error() {
        assert!(matches!(
            verify_password("secret", "not-a-hash"),
            Err(AppError::Internal(_))
        ));
    }

    #[test]
    fn jwt_roundtrip_preserves_identity() {
        let config = test_config();
        let user = test_user();
        let token = generate_jwt(&user, &config).unwrap();
        let claims = validate_jwt(&token, &config).unwrap().claims;
        assert_eq!(claims.sub, user.id.to_string());
        assert_eq!(claims.email, user.email);
        assert!(!claims.is_admin);
    }

    #[test]
    fn jwt_rejects_wrong_secret() {
        let config = test_config();
        let user = test_user();
        let token = generate_jwt(&user, &config).unwrap();
        let mut other = config.clone();
        other.auth.jwt_secret = "another-secret-that-is-long-enough".to_string();
        assert!(matches!(validate_jwt(&token, &other), Err(AppError::Auth(_))));
    }

    #[test]
    fn token_extraction_handles_valid_and_invalid_headers() {
        let mut headers = header::HeaderMap::new();
        headers.insert(header::AUTHORIZATION, "Bearer abc.def.ghi".parse().unwrap());
        assert_eq!(extract_token_from_headers(&headers).unwrap(), "abc.def.ghi");

        headers.insert(header::AUTHORIZATION, "Basic abc".parse().unwrap());
        assert!(extract_token_from_headers(&headers).is_err());

        headers.insert(header::AUTHORIZATION, "Bearer   ".parse().unwrap());
        assert!(extract_token_from_headers(&headers).is_err());

        assert!(extract_token_from_headers(&header::HeaderMap::new()).is_err());
    }

    #[test]
    fn email_normalization_and_validation() {
        assert_eq!(normalize_email("  User@Example.COM "), "user@example.com");
        assert!(validate_email("user@example.com").is_ok());
        for invalid in ["", "plain", "a@b", "@example.com", "a@@b.com", "a b@example.com", "a@.com"] {
            assert!(validate_email(invalid).is_err(), "expected invalid: {invalid}");
        }
    }

    #[test]
    fn password_length_bounds_are_enforced() {
        assert!(validate_password("short").is_err());
        assert!(validate_password("long-enough").is_ok());
        assert!(validate_password(&"a".repeat(MAX_PASSWORD_LEN + 1)).is_err());
    }
}
