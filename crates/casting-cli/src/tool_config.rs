use serde::{Deserialize, Serialize};
use version_migrate::migrator;
use version_migrate::DeriveQueryable as Queryable;
use version_migrate::{IntoDomain, MigratesTo, Migrator, Versioned};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum ToolType {
    Cli { bin_path: String },
    Api { spec_url: String, base_url: String },
    Expert,
}

// Version 1.0.0 - Old format with direct bin_path
#[derive(Debug, Serialize, Deserialize, Versioned)]
#[versioned(version = "1.0.0")]
pub struct ToolConfigV1 {
    pub tool_name: String,
    pub bin_path: String,
    pub persona: Option<String>,
    pub created_at: String,
}

// Version 2.0.0 - New format with ToolType
#[derive(Debug, Serialize, Deserialize, Versioned)]
#[versioned(version = "2.0.0")]
pub struct ToolConfigV2 {
    pub tool_name: String,
    #[serde(flatten)]
    pub tool_type: ToolType,
    pub persona: Option<String>,
    pub created_at: String,
}

// Domain model (current ToolConfig)
#[derive(Debug, Serialize, Deserialize, Queryable)]
#[queryable(entity = "tool_config")]
pub struct ToolConfig {
    pub tool_name: String,
    #[serde(flatten)]
    pub tool_type: ToolType,
    pub persona: Option<String>,
    pub created_at: String,
}

// Migration: V1 -> V2
impl MigratesTo<ToolConfigV2> for ToolConfigV1 {
    fn migrate(self) -> ToolConfigV2 {
        ToolConfigV2 {
            tool_name: self.tool_name,
            tool_type: ToolType::Cli {
                bin_path: self.bin_path,
            },
            persona: self.persona,
            created_at: self.created_at,
        }
    }
}

// Conversion: V2 -> Domain
impl IntoDomain<ToolConfig> for ToolConfigV2 {
    fn into_domain(self) -> ToolConfig {
        ToolConfig {
            tool_name: self.tool_name,
            tool_type: self.tool_type,
            persona: self.persona,
            created_at: self.created_at,
        }
    }
}

impl version_migrate::FromDomain<ToolConfig> for ToolConfigV2 {
    fn from_domain(config: ToolConfig) -> Self {
        ToolConfigV2 {
            tool_name: config.tool_name,
            tool_type: config.tool_type,
            persona: config.persona,
            created_at: config.created_at,
        }
    }
}

/// Setup migrator for ToolConfig versioning
pub fn setup_config_migrator() -> anyhow::Result<Migrator> {
    Ok(migrator!("tool_config" => [ToolConfigV1, ToolConfigV2, ToolConfig], save = true)?)
}
