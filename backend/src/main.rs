mod api;
mod auth;
mod config;
mod db;
mod error;
mod models;
mod services;
mod workflow;

use actix_cors::Cors;
use actix_web::{middleware, App, HttpServer};
use dotenv::dotenv;
use log::info;

use crate::api::routes;
use crate::config::AppConfig;
use crate::db::{init_mongodb, init_postgres, init_redis};

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    // Load environment variables from .env file
    dotenv().ok();
    
    // Initialize logger
    env_logger::init_from_env(env_logger::Env::new().default_filter_or("info"));
    
    // Load application configuration
    let config = AppConfig::from_env().expect("Failed to load configuration");
    
    // Initialize database connections
    let pg_pool = init_postgres(&config.database.postgres_url).await
        .expect("Failed to connect to PostgreSQL");
    
    let mongo_client = init_mongodb(&config.database.mongodb_url).await
        .expect("Failed to connect to MongoDB");
    
    let redis_client = init_redis(&config.database.redis_url)
        .expect("Failed to connect to Redis");
    
    info!("Starting server at http://{}:{}", config.server.host, config.server.port);
    
    // Start HTTP server
    HttpServer::new(move || {
        // Configure CORS
        let cors = Cors::default()
            .allowed_origin(&config.server.frontend_url)
            .allowed_methods(vec!["GET", "POST", "PUT", "DELETE"])
            .allowed_headers(vec!["Authorization", "Content-Type"])
            .max_age(3600);
        
        App::new()
            .wrap(middleware::Logger::default())
            .wrap(cors)
            .configure(|cfg| routes::configure(cfg, pg_pool.clone(), mongo_client.clone(), redis_client.clone()))
    })
    .bind(format!("{}:{}", config.server.host, config.server.port))?
    .run()
    .await
}