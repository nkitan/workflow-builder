use std::collections::HashMap;
use std::sync::Arc;

use actix_web::{web, HttpResponse};
use chrono::Utc;
use mongodb::bson::{self, doc, Document};
use mongodb::options::ReplaceOptions;
use mongodb::Client as MongoClient;
use sqlx::PgPool;
use uuid::Uuid;

use crate::api::validation::required_text;
use crate::auth::AuthenticatedUser;
use crate::error::AppError;
use crate::models::integration::{
    CreateIntegrationRequest, Integration, IntegrationCredentials, IntegrationElement,
    IntegrationElementsResponse, IntegrationMetadata, IntegrationResponse, UpdateIntegrationRequest,
};
use crate::workflow::elements::ElementRegistry;

const DATABASE_NAME: &str = "workflow_builder";
const MAX_CREDENTIALS: usize = 50;
const MAX_CREDENTIAL_VALUE_LEN: usize = 10_000;
const MAX_METADATA_BYTES: usize = 64 * 1024;

const INTEGRATION_COLUMNS: &str =
    "id, user_id, name, integration_type, is_active, created_at, updated_at";

fn credentials_collection(
    mongo: &MongoClient,
) -> mongodb::Collection<Document> {
    mongo
        .database(DATABASE_NAME)
        .collection("integration_credentials")
}

fn metadata_collection(mongo: &MongoClient) -> mongodb::Collection<Document> {
    mongo
        .database(DATABASE_NAME)
        .collection("integration_metadata")
}

fn validate_credentials(credentials: &HashMap<String, String>) -> Result<(), AppError> {
    if credentials.len() > MAX_CREDENTIALS {
        return Err(AppError::Validation(format!(
            "At most {MAX_CREDENTIALS} credential fields are allowed"
        )));
    }
    for (key, value) in credentials {
        let trimmed_key = key.trim();
        if trimmed_key.is_empty() || trimmed_key.len() > 100 {
            return Err(AppError::Validation(
                "Credential keys must be between 1 and 100 characters".to_string(),
            ));
        }
        if value.len() > MAX_CREDENTIAL_VALUE_LEN {
            return Err(AppError::Validation(format!(
                "Credential values must be at most {MAX_CREDENTIAL_VALUE_LEN} characters"
            )));
        }
    }
    Ok(())
}

fn validate_metadata(metadata: &serde_json::Value) -> Result<(), AppError> {
    let size = serde_json::to_vec(metadata)
        .map_err(|_| AppError::Validation("Invalid metadata payload".to_string()))?
        .len();
    if size > MAX_METADATA_BYTES {
        return Err(AppError::Validation(format!(
            "Metadata must be at most {MAX_METADATA_BYTES} bytes"
        )));
    }
    Ok(())
}

async fn upsert_credentials(
    mongo: &MongoClient,
    integration_id: &str,
    credentials: HashMap<String, String>,
) -> Result<(), AppError> {
    validate_credentials(&credentials)?;
    let collection = credentials_collection(mongo);
    let now = Utc::now();
    let existing = collection
        .find_one(doc! { "integrationId": integration_id }, None)
        .await?;
    let created_at = match existing {
        Some(document) => bson::from_document::<IntegrationCredentials>(document)?.created_at,
        None => now,
    };
    let record = IntegrationCredentials {
        integration_id: integration_id.to_string(),
        credentials,
        created_at,
        updated_at: now,
    };
    collection
        .replace_one(
            doc! { "integrationId": integration_id },
            bson::to_document(&record)?,
            ReplaceOptions::builder().upsert(true).build(),
        )
        .await?;
    Ok(())
}

async fn upsert_metadata(
    mongo: &MongoClient,
    integration_id: &str,
    metadata: serde_json::Value,
) -> Result<(), AppError> {
    validate_metadata(&metadata)?;
    let collection = metadata_collection(mongo);
    let now = Utc::now();
    let existing = collection
        .find_one(doc! { "integrationId": integration_id }, None)
        .await?;
    let created_at = match existing {
        Some(document) => bson::from_document::<IntegrationMetadata>(document)?.created_at,
        None => now,
    };
    let record = IntegrationMetadata {
        integration_id: integration_id.to_string(),
        metadata,
        created_at,
        updated_at: now,
    };
    collection
        .replace_one(
            doc! { "integrationId": integration_id },
            bson::to_document(&record)?,
            ReplaceOptions::builder().upsert(true).build(),
        )
        .await?;
    Ok(())
}

async fn fetch_metadata(
    mongo: &MongoClient,
    integration_id: &str,
) -> Result<Option<serde_json::Value>, AppError> {
    let document = metadata_collection(mongo)
        .find_one(doc! { "integrationId": integration_id }, None)
        .await?;
    match document {
        Some(document) => Ok(Some(
            bson::from_document::<IntegrationMetadata>(document)?.metadata,
        )),
        None => Ok(None),
    }
}

pub async fn get_integrations(
    auth: AuthenticatedUser,
    pool: web::Data<PgPool>,
    mongo: web::Data<MongoClient>,
) -> Result<HttpResponse, AppError> {
    let integrations = sqlx::query_as::<_, Integration>(&format!(
        "SELECT {INTEGRATION_COLUMNS} FROM integrations WHERE user_id = $1 ORDER BY created_at DESC"
    ))
    .bind(auth.user_id)
    .fetch_all(pool.get_ref())
    .await?;

    let mut response = Vec::with_capacity(integrations.len());
    for integration in integrations {
        let metadata = fetch_metadata(mongo.get_ref(), &integration.id.to_string()).await?;
        response.push(IntegrationResponse::from_integration(integration, metadata));
    }
    Ok(HttpResponse::Ok().json(response))
}

pub async fn create_integration(
    auth: AuthenticatedUser,
    pool: web::Data<PgPool>,
    mongo: web::Data<MongoClient>,
    payload: web::Json<CreateIntegrationRequest>,
) -> Result<HttpResponse, AppError> {
    let name = required_text("Integration name", &payload.name, 200)?;
    validate_credentials(&payload.credentials)?;
    if let Some(metadata) = &payload.metadata {
        validate_metadata(metadata)?;
    }

    let integration = sqlx::query_as::<_, Integration>(&format!(
        r#"
        INSERT INTO integrations (user_id, name, integration_type, is_active)
        VALUES ($1, $2, $3, true)
        RETURNING {INTEGRATION_COLUMNS}
        "#
    ))
    .bind(auth.user_id)
    .bind(&name)
    .bind(payload.integration_type)
    .fetch_one(pool.get_ref())
    .await?;

    let integration_id = integration.id.to_string();
    let mongo_result: Result<(), AppError> = async {
        if !payload.credentials.is_empty() {
            upsert_credentials(mongo.get_ref(), &integration_id, payload.credentials.clone()).await?;
        }
        if let Some(metadata) = &payload.metadata {
            upsert_metadata(mongo.get_ref(), &integration_id, metadata.clone()).await?;
        }
        Ok(())
    }
    .await;

    if let Err(err) = mongo_result {
        let _ = sqlx::query("DELETE FROM integrations WHERE id = $1")
            .bind(integration.id)
            .execute(pool.get_ref())
            .await;
        return Err(err);
    }

    let metadata = payload.metadata.clone();
    Ok(HttpResponse::Created().json(IntegrationResponse::from_integration(
        integration,
        metadata,
    )))
}

pub async fn get_integration(
    auth: AuthenticatedUser,
    pool: web::Data<PgPool>,
    mongo: web::Data<MongoClient>,
    id: web::Path<Uuid>,
) -> Result<HttpResponse, AppError> {
    let integration = fetch_owned_integration(pool.get_ref(), id.into_inner(), &auth).await?;
    let metadata = fetch_metadata(mongo.get_ref(), &integration.id.to_string()).await?;
    Ok(HttpResponse::Ok().json(IntegrationResponse::from_integration(
        integration,
        metadata,
    )))
}

pub async fn update_integration(
    auth: AuthenticatedUser,
    pool: web::Data<PgPool>,
    mongo: web::Data<MongoClient>,
    id: web::Path<Uuid>,
    payload: web::Json<UpdateIntegrationRequest>,
) -> Result<HttpResponse, AppError> {
    let integration_id = id.into_inner();
    let current = fetch_owned_integration(pool.get_ref(), integration_id, &auth).await?;

    let name = match &payload.name {
        Some(value) => required_text("Integration name", value, 200)?,
        None => current.name,
    };
    let is_active = payload.is_active.unwrap_or(current.is_active);

    let integration = sqlx::query_as::<_, Integration>(&format!(
        r#"
        UPDATE integrations
        SET name = $1, is_active = $2, updated_at = NOW()
        WHERE id = $3
        RETURNING {INTEGRATION_COLUMNS}
        "#
    ))
    .bind(&name)
    .bind(is_active)
    .bind(integration_id)
    .fetch_one(pool.get_ref())
    .await?;

    let id_string = integration_id.to_string();
    if let Some(credentials) = &payload.credentials {
        upsert_credentials(mongo.get_ref(), &id_string, credentials.clone()).await?;
    }
    if let Some(metadata) = &payload.metadata {
        upsert_metadata(mongo.get_ref(), &id_string, metadata.clone()).await?;
    }

    let metadata = fetch_metadata(mongo.get_ref(), &id_string).await?;
    Ok(HttpResponse::Ok().json(IntegrationResponse::from_integration(
        integration,
        metadata,
    )))
}

pub async fn delete_integration(
    auth: AuthenticatedUser,
    pool: web::Data<PgPool>,
    mongo: web::Data<MongoClient>,
    id: web::Path<Uuid>,
) -> Result<HttpResponse, AppError> {
    let integration_id = id.into_inner();
    let result = sqlx::query(
        "DELETE FROM integrations WHERE id = $1 AND (user_id = $2 OR $3)",
    )
    .bind(integration_id)
    .bind(auth.user_id)
    .bind(auth.is_admin)
    .execute(pool.get_ref())
    .await?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound("Integration not found".to_string()));
    }

    let id_string = integration_id.to_string();
    if let Err(err) = credentials_collection(mongo.get_ref())
        .delete_one(doc! { "integrationId": &id_string }, None)
        .await
    {
        log::warn!("Failed to delete credentials for integration {id_string}: {err}");
    }
    if let Err(err) = metadata_collection(mongo.get_ref())
        .delete_one(doc! { "integrationId": &id_string }, None)
        .await
    {
        log::warn!("Failed to delete metadata for integration {id_string}: {err}");
    }

    Ok(HttpResponse::NoContent().finish())
}

pub async fn get_integration_elements(
    _auth: AuthenticatedUser,
    registry: web::Data<Arc<ElementRegistry>>,
) -> Result<HttpResponse, AppError> {
    let elements: Vec<IntegrationElement> = registry
        .get_ref()
        .list_elements()
        .into_iter()
        .cloned()
        .collect();
    Ok(HttpResponse::Ok().json(IntegrationElementsResponse {
        elements,
        categories: registry.get_ref().list_categories(),
    }))
}

async fn fetch_owned_integration(
    pool: &PgPool,
    integration_id: Uuid,
    auth: &AuthenticatedUser,
) -> Result<Integration, AppError> {
    sqlx::query_as::<_, Integration>(&format!(
        "SELECT {INTEGRATION_COLUMNS} FROM integrations WHERE id = $1 AND (user_id = $2 OR $3)"
    ))
    .bind(integration_id)
    .bind(auth.user_id)
    .bind(auth.is_admin)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::NotFound("Integration not found".to_string()))
}
