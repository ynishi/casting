/// Error types for casting-core
use std::fmt;

#[derive(Debug)]
pub enum CastingError {
    /// Tool not found in PATH
    ToolNotFound(String),
    /// Configuration error
    ConfigError(String),
    /// API error
    ApiError(String),
}

impl fmt::Display for CastingError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CastingError::ToolNotFound(tool) => write!(f, "Tool '{}' not found in PATH", tool),
            CastingError::ConfigError(msg) => write!(f, "Configuration error: {}", msg),
            CastingError::ApiError(msg) => write!(f, "API error: {}", msg),
        }
    }
}

impl std::error::Error for CastingError {}
