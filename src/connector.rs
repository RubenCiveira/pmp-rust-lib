use async_trait::async_trait;
use serde_json::Value;
use crate::types::{Auth, Backend};

#[derive(Debug, Clone)]
pub struct Connector {
    pub backend: Backend,
    /// base_url opcional (ej. GitLab self-managed / Jira DC).
    pub base_url: Option<String>,
    /// auth gestionada fuera; aquí solo se “inyecta”.
    pub auth: Auth,
    /// cabeceras extra opcionales
    pub headers: Vec<(String, String)>,
    /// tiempo de espera, etc. (opcional)
    pub timeout_ms: Option<u64>,
}

/// Si quieres permitir conectores “custom”, define un trait:
#[async_trait]
pub trait HttpClient: Send + Sync {
    async fn get(&self, url: &str, headers: &[(&str, &str)]) -> anyhow::Result<bytes::Bytes>;
    async fn post_json(&self, url: &str, headers: &[(&str, &str)], body: &Value) -> anyhow::Result<bytes::Bytes>;
    async fn patch_json(&self, url: &str, headers: &[(&str, &str)], body: &Value) -> anyhow::Result<bytes::Bytes>;
    async fn put_json(&self, url: &str, headers: &[(&str, &str)], body: &Value) -> anyhow::Result<bytes::Bytes>;
    async fn delete(&self, url: &str, headers: &[(&str, &str)]) -> anyhow::Result<bytes::Bytes>;
}
