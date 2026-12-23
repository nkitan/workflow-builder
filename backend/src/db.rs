use anyhow::{Context, Result};
use mongodb::{options::ClientOptions, Client as MongoClient};
use redis::Client as RedisClient;
use sqlx::postgres::{PgPool, PgPoolOptions};
use std::time::Duration;

pub async fn init_postgres(database_url: &str) -> Result<PgPool> {
    let pool = PgPoolOptions::new()
        .max_connections(10)
        .acquire_timeout(Duration::from_secs(3))
        .connect(database_url)
        .await
        .context("failed to connect to PostgreSQL")?;

    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .context("failed to run database migrations")?;

    Ok(pool)
}

pub async fn init_mongodb(mongodb_url: &str) -> Result<MongoClient> {
    let mut client_options = ClientOptions::parse(mongodb_url)
        .await
        .context("invalid MongoDB connection options")?;
    client_options.app_name = Some("workflow-builder".to_string());

    let client = MongoClient::with_options(client_options)
        .context("failed to create MongoDB client")?;

    client
        .database("admin")
        .run_command(mongodb::bson::doc! { "ping": 1 }, None)
        .await
        .context("failed to ping MongoDB")?;

    Ok(client)
}

pub fn init_redis(redis_url: &str) -> Result<RedisClient> {
    let client = RedisClient::open(redis_url).context("invalid Redis URL")?;

    let mut conn = client
        .get_connection()
        .context("failed to connect to Redis")?;
    redis::cmd("PING")
        .query::<String>(&mut conn)
        .context("Redis ping failed")?;

    Ok(client)
}
