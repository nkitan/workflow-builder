use anyhow::{bail, Context, Result};
use serde::Deserialize;
use std::env;

#[derive(Debug, Deserialize, Clone)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
    pub frontend_url: String,
}

#[derive(Debug, Deserialize, Clone)]
pub struct DatabaseConfig {
    pub postgres_url: String,
    pub mongodb_url: String,
    pub redis_url: String,
}

#[derive(Debug, Deserialize, Clone)]
pub struct S3Config {
    pub endpoint: String,
    pub region: String,
    pub bucket: String,
    pub access_key: String,
    pub secret_key: String,
}

#[derive(Debug, Deserialize, Clone)]
pub struct AuthConfig {
    pub jwt_secret: String,
    /// Token lifetime in seconds.
    pub token_expiration: i64,
}

#[derive(Debug, Deserialize, Clone)]
pub struct AppConfig {
    pub server: ServerConfig,
    pub database: DatabaseConfig,
    pub s3: S3Config,
    pub auth: AuthConfig,
}

impl AppConfig {
    pub fn from_env() -> Result<Self> {
        let port_raw = env::var("SERVER_PORT").unwrap_or_else(|_| "8080".to_string());
        let port: u16 = port_raw
            .parse()
            .with_context(|| format!("SERVER_PORT must be a valid port number, got {port_raw:?}"))?;
        if port == 0 {
            bail!("SERVER_PORT must not be 0");
        }

        let token_expiration_raw =
            env::var("TOKEN_EXPIRATION").unwrap_or_else(|_| "86400".to_string());
        let token_expiration: i64 = token_expiration_raw.parse().with_context(|| {
            format!("TOKEN_EXPIRATION must be an integer number of seconds, got {token_expiration_raw:?}")
        })?;
        if token_expiration <= 0 {
            bail!("TOKEN_EXPIRATION must be greater than 0 seconds");
        }
        if token_expiration > 60 * 60 * 24 * 365 {
            bail!("TOKEN_EXPIRATION must not exceed one year (31536000 seconds)");
        }

        let config = Self {
            server: ServerConfig {
                host: env::var("SERVER_HOST").unwrap_or_else(|_| "127.0.0.1".to_string()),
                port,
                frontend_url: env::var("FRONTEND_URL")
                    .unwrap_or_else(|_| "http://localhost:3000".to_string()),
            },
            database: DatabaseConfig {
                postgres_url: required_env("POSTGRES_URL")?,
                mongodb_url: required_env("MONGODB_URL")?,
                redis_url: required_env("REDIS_URL")?,
            },
            s3: S3Config {
                endpoint: env::var("S3_ENDPOINT")
                    .unwrap_or_else(|_| "http://localhost:9000".to_string()),
                region: env::var("S3_REGION").unwrap_or_else(|_| "us-east-1".to_string()),
                bucket: env::var("S3_BUCKET").unwrap_or_else(|_| "workflow-builder".to_string()),
                access_key: required_env("S3_ACCESS_KEY")?,
                secret_key: required_env("S3_SECRET_KEY")?,
            },
            auth: AuthConfig {
                jwt_secret: required_env("JWT_SECRET")?,
                token_expiration,
            },
        };

        config.validate()?;
        Ok(config)
    }

    pub fn validate(&self) -> Result<()> {
        if self.server.host.trim().is_empty() {
            bail!("SERVER_HOST must not be empty");
        }
        if self.auth.jwt_secret.len() < 32 {
            bail!("JWT_SECRET must be at least 32 characters long");
        }
        for (name, value) in [
            ("POSTGRES_URL", &self.database.postgres_url),
            ("MONGODB_URL", &self.database.mongodb_url),
            ("REDIS_URL", &self.database.redis_url),
        ] {
            if value.trim().is_empty() {
                bail!("{name} must not be empty");
            }
        }
        Ok(())
    }
}

fn required_env(name: &str) -> Result<String> {
    let value = env::var(name).with_context(|| format!("{name} is required"))?;
    if value.trim().is_empty() {
        bail!("{name} must not be empty");
    }
    Ok(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn valid_config() -> AppConfig {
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
                jwt_secret: "a".repeat(32),
                token_expiration: 3600,
            },
        }
    }

    #[test]
    fn validate_accepts_well_formed_config() {
        assert!(valid_config().validate().is_ok());
    }

    #[test]
    fn validate_rejects_short_jwt_secret() {
        let mut config = valid_config();
        config.auth.jwt_secret = "short".to_string();
        let err = config.validate().unwrap_err().to_string();
        assert!(err.contains("JWT_SECRET"));
    }

    #[test]
    fn validate_rejects_empty_database_url() {
        let mut config = valid_config();
        config.database.postgres_url = "   ".to_string();
        let err = config.validate().unwrap_err().to_string();
        assert!(err.contains("POSTGRES_URL"));
    }
}
