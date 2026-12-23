use std::sync::Arc;

use actix_web::web;
use mongodb::Client as MongoClient;
use redis::Client as RedisClient;
use sqlx::PgPool;

use crate::api::handlers::{auth, integrations, subscriptions, users, workflows};
use crate::config::AppConfig;
use crate::workflow::elements::ElementRegistry;
use crate::workflow::engine::WorkflowEngine;

pub fn configure(
    cfg: &mut web::ServiceConfig,
    db_pool: PgPool,
    mongo_client: MongoClient,
    redis_client: RedisClient,
    config: AppConfig,
    engine: WorkflowEngine,
    registry: Arc<ElementRegistry>,
) {
    cfg.app_data(web::Data::new(db_pool))
        .app_data(web::Data::new(mongo_client))
        .app_data(web::Data::new(redis_client))
        .app_data(web::Data::new(config))
        .app_data(web::Data::new(engine))
        .app_data(web::Data::new(registry))
        .service(
            web::scope("/api")
                // Auth routes
                .service(
                    web::scope("/auth")
                        .route("/register", web::post().to(auth::register))
                        .route("/login", web::post().to(auth::login))
                        .route("/me", web::get().to(auth::me)),
                )
                // User routes
                .service(
                    web::scope("/users")
                        .route("", web::get().to(users::get_users))
                        .route("/{id}", web::get().to(users::get_user))
                        .route("/{id}", web::put().to(users::update_user))
                        .route("/{id}", web::delete().to(users::delete_user)),
                )
                // Workflow routes
                .service(
                    web::scope("/workflows")
                        .route("", web::get().to(workflows::get_workflows))
                        .route("", web::post().to(workflows::create_workflow))
                        .route("/{id}", web::get().to(workflows::get_workflow))
                        .route("/{id}", web::put().to(workflows::update_workflow))
                        .route("/{id}", web::delete().to(workflows::delete_workflow))
                        .route(
                            "/{id}/definition",
                            web::get().to(workflows::get_workflow_definition),
                        )
                        .route(
                            "/{id}/definition",
                            web::put().to(workflows::update_workflow_definition),
                        )
                        .route("/{id}/execute", web::post().to(workflows::execute_workflow))
                        .route(
                            "/{id}/executions",
                            web::get().to(workflows::get_workflow_executions),
                        )
                        .route(
                            "/{id}/executions/{execution_id}",
                            web::get().to(workflows::get_workflow_execution),
                        ),
                )
                // Integration routes
                .service(
                    web::scope("/integrations")
                        .route(
                            "/elements",
                            web::get().to(integrations::get_integration_elements),
                        )
                        .route("", web::get().to(integrations::get_integrations))
                        .route("", web::post().to(integrations::create_integration))
                        .route("/{id}", web::get().to(integrations::get_integration))
                        .route("/{id}", web::put().to(integrations::update_integration))
                        .route("/{id}", web::delete().to(integrations::delete_integration)),
                )
                // Subscription routes
                .service(
                    web::scope("/subscriptions")
                        .route("", web::get().to(subscriptions::get_subscription))
                        .route("", web::post().to(subscriptions::create_subscription))
                        .route("", web::put().to(subscriptions::update_subscription))
                        .route("/plans", web::get().to(subscriptions::get_plans)),
                ),
        );
}
