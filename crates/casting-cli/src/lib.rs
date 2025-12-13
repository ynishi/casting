/// Casting CLI - Cast a Persona onto your CLI or API
///
/// This library provides functionality to wrap command-line tools and APIs
/// with AI-powered personas using Claude Code.
pub mod api;
pub mod cli;
pub mod commands;
pub mod error;
pub mod prompt;
pub mod tool_config;
pub mod utils;

// Re-export commonly used types
pub use cli::{Cli, Commands, TypeArg};
pub use commands::{handle_completion, handle_list, handle_make, handle_repl};
pub use tool_config::{ToolConfig, ToolType};
