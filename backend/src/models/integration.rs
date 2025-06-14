use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::types::uuid::Uuid;
use std::collections::HashMap;

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct Integration {
    pub id: Uuid,
    pub user_id: Uuid,
    pub name: String,
    pub integration_type: IntegrationType,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "integration_type", rename_all = "lowercase")]
pub enum IntegrationType {
    OpenAI,
    Claude,
    Google,
    Zapier,
    N8n,
    Email,
    WhatsApp,
    Custom,
}

// Sensitive integration credentials stored in MongoDB
#[derive(Debug, Serialize, Deserialize)]
pub struct IntegrationCredentials {
    pub integration_id: String,
    pub credentials: HashMap<String, String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

// Integration metadata stored in MongoDB
#[derive(Debug, Serialize, Deserialize)]
pub struct IntegrationMetadata {
    pub integration_id: String,
    pub metadata: serde_json::Value,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CreateIntegrationRequest {
    pub name: String,
    pub integration_type: IntegrationType,
    pub credentials: HashMap<String, String>,
    pub metadata: Option<serde_json::Value>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UpdateIntegrationRequest {
    pub name: Option<String>,
    pub is_active: Option<bool>,
    pub credentials: Option<HashMap<String, String>>,
    pub metadata: Option<serde_json::Value>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct IntegrationResponse {
    pub id: Uuid,
    pub user_id: Uuid,
    pub name: String,
    pub integration_type: IntegrationType,
    pub is_active: bool,
    pub metadata: Option<serde_json::Value>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

// Library of available integration elements
#[derive(Debug, Serialize, Deserialize)]
pub struct IntegrationElement {
    pub id: String,
    pub name: String,
    pub description: String,
    pub category: String,
    pub integration_type: IntegrationType,
    pub icon_url: String,
    pub inputs: Vec<ElementPort>,
    pub outputs: Vec<ElementPort>,
    pub config_schema: serde_json::Value,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ElementPort {
    pub id: String,
    pub name: String,
    pub description: String,
    pub data_type: String,
    pub required: bool,
}

// Integration element library response
#[derive(Debug, Serialize, Deserialize)]
pub struct IntegrationElementsResponse {
    pub elements: Vec<IntegrationElement>,
    pub categories: Vec<String>,
}