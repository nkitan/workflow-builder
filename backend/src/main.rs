mod api;
mod auth;
mod config;
mod db;
mod error;
mod models;
mod workflow;

use std::sync::Arc;

use actix_cors::Cors;
use actix_web::{middleware, App, HttpServer};
use dotenv::dotenv;
use log::info;

use crate::api::routes;
use crate::config::AppConfig;
use crate::db::{init_mongodb, init_postgres, init_redis};
use crate::workflow::elements::ElementRegistry;
use crate::workflow::engine::WorkflowEngine;

#[actix_web::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenv().ok();
    env_logger::init_from_env(env_logger::Env::new().default_filter_or("info"));

    let config = AppConfig::from_env()?;

    let pg_pool = init_postgres(&config.database.postgres_url).await?;
    let mongo_client = init_mongodb(&config.database.mongodb_url).await?;
    let redis_client = init_redis(&config.database.redis_url)?;
    let registry = Arc::new(ElementRegistry::new());
    let engine = WorkflowEngine::new(mongo_client.clone(), registry.clone());

    let bind_addr = format!("{}:{}", config.server.host, config.server.port);
    info!("Starting server at http://{bind_addr}");

    HttpServer::new(move || {
        let cors = Cors::default()
            .allowed_origin(&config.server.frontend_url)
            .allowed_methods(vec!["GET", "POST", "PUT", "DELETE"])
            .allowed_headers(vec!["Authorization", "Content-Type"])
            .max_age(3600);

        App::new()
            .wrap(middleware::Logger::default())
            .wrap(cors)
            .configure(|cfg| {
                routes::configure(
                    cfg,
                    pg_pool.clone(),
                    mongo_client.clone(),
                    redis_client.clone(),
                    config.clone(),
                    engine.clone(),
                    registry.clone(),
                )
            })
    })
    .bind(&bind_addr)?
    .run()
    .await?;

    Ok(())
}
