use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::types::uuid::Uuid;
use std::collections::HashMap;

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Integration {
    pub id: Uuid,
    pub user_id: Uuid,
    pub name: String,
    pub integration_type: IntegrationType,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, sqlx::Type, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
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

/// Sensitive integration credentials stored in MongoDB. Never returned by the API.
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IntegrationCredentials {
    pub integration_id: String,
    pub credentials: HashMap<String, String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Integration metadata stored in MongoDB.
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IntegrationMetadata {
    pub integration_id: String,
    pub metadata: serde_json::Value,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateIntegrationRequest {
    pub name: String,
    pub integration_type: IntegrationType,
    #[serde(default)]
    pub credentials: HashMap<String, String>,
    pub metadata: Option<serde_json::Value>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateIntegrationRequest {
    pub name: Option<String>,
    pub is_active: Option<bool>,
    pub credentials: Option<HashMap<String, String>>,
    pub metadata: Option<serde_json::Value>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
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

impl IntegrationResponse {
    pub fn from_integration(
        integration: Integration,
        metadata: Option<serde_json::Value>,
    ) -> Self {
        Self {
            id: integration.id,
            user_id: integration.user_id,
            name: integration.name,
            integration_type: integration.integration_type,
            is_active: integration.is_active,
            metadata,
            created_at: integration.created_at,
            updated_at: integration.updated_at,
        }
    }
}

/// Library of available integration elements.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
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

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ElementPort {
    pub id: String,
    pub name: String,
    pub description: String,
    pub data_type: String,
    pub required: bool,
}

/// Integration element library response.
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IntegrationElementsResponse {
    pub elements: Vec<IntegrationElement>,
    pub categories: Vec<String>,
}
