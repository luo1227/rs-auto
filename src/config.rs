use serde::{Deserialize, Serialize};
use std::fs;

#[derive(Debug, Serialize, Deserialize)]
pub struct ModelEntry {
    pub aname: String,
    pub model_name: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct KeyEntry {
    pub aname: String,
    pub api_key: String,
    pub base_url: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AIConfig {
    pub model_list: Vec<ModelEntry>,
    pub api_key_list: Vec<KeyEntry>,
}

impl AIConfig {
    pub fn load() -> Result<Self, Box<dyn std::error::Error>> {
        let content = fs::read_to_string("ai_config.json")?;
        let config: AIConfig = serde_json::from_str(&content)?;
        Ok(config)
    }

    pub fn default_key(&self) -> Option<&str> {
        self.api_key_list.first().map(|k| k.api_key.as_str())
    }

    pub fn default_model(&self) -> Option<&str> {
        self.model_list.first().map(|m| m.model_name.as_str())
    }
}
