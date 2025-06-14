use anyhow::Result;
use mongodb::{Client as MongoClient, options::ClientOptions};
use redis::{Client as RedisClient};
use sqlx::postgres::{PgPool, PgPoolOptions};
use std::time::Duration;

pub async fn init_postgres(database_url: &str) -> Result<PgPool> {
    let pool = PgPoolOptions::new()
        .max_connections(10)
        .acquire_timeout(Duration::from_secs(3))
        .connect(database_url)
        .await?;
    
    // Run migrations
    sqlx::migrate!("./migrations")
        .run(&pool)
        .await?;
    
    Ok(pool)
}

pub async fn init_mongodb(mongodb_url: &str) -> Result<MongoClient> {
    let mut client_options = ClientOptions::parse(mongodb_url).await?;
    client_options.app_name = Some("workflow-builder".to_string());
    
    let client = MongoClient::with_options(client_options)?;
    
    // Ping the database to test the connection
    client.database("admin").run_command(mongodb::bson::doc! {"ping": 1}, None).await?;
    
    Ok(client)
}

pub fn init_redis(redis_url: &str) -> Result<RedisClient> {
    let client = RedisClient::open(redis_url)?;
    
    // Test the connection
    let mut conn = client.get_connection()?;
    redis::cmd("PING").query::<String>(&mut conn)?;
    
    Ok(client)
}