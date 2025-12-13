/// Casting CLI - Cast a Persona onto your CLI or API
///
/// This library provides functionality to wrap command-line tools and APIs
/// with AI-powered personas using Claude Code.
pub mod cli;
pub mod commands;

// Re-export core types from casting-core
pub use casting_core::{ToolConfig, ToolType};

// Re-export CLI types
pub use cli::{Cli, Commands, TypeArg};
pub use commands::{handle_completion, handle_gui, handle_list, handle_make, handle_repl};
