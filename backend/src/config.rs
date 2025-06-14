use serde::Deserialize;
use std::env;
use anyhow::Result;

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
    pub token_expiration: i64, // in seconds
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
        Ok(Self {
            server: ServerConfig {
                host: env::var("SERVER_HOST").unwrap_or_else(|_| "127.0.0.1".to_string()),
                port: env::var("SERVER_PORT").unwrap_or_else(|_| "8080".to_string()).parse()?,
                frontend_url: env::var("FRONTEND_URL").unwrap_or_else(|_| "http://localhost:3000".to_string()),
            },
            database: DatabaseConfig {
                postgres_url: env::var("POSTGRES_URL")?,
                mongodb_url: env::var("MONGODB_URL")?,
                redis_url: env::var("REDIS_URL")?,
            },
            s3: S3Config {
                endpoint: env::var("S3_ENDPOINT")?,
                region: env::var("S3_REGION").unwrap_or_else(|_| "us-east-1".to_string()),
                bucket: env::var("S3_BUCKET")?,
                access_key: env::var("S3_ACCESS_KEY")?,
                secret_key: env::var("S3_SECRET_KEY")?,
            },
            auth: AuthConfig {
                jwt_secret: env::var("JWT_SECRET")?,
                token_expiration: env::var("TOKEN_EXPIRATION")
                    .unwrap_or_else(|_| "86400".to_string()) // 24 hours
                    .parse()?,
            },
        })
    }
}