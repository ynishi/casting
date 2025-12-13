/// Core functionality for Casting - shared between CLI and GUI
pub mod api;
pub mod error;
pub mod prompt;
pub mod tool_config;
pub mod utils;

// Re-export commonly used types
pub use tool_config::{ToolConfig, ToolType};
pub use prompt::generate_system_prompt;
pub use api::{fetch_api_spec, format_api_spec_as_help};
pub use utils::{
    find_tool_binary,
    get_tool_help,
    get_tool_config_dir,
    resolve_tool_name,
    generate_unique_aliases,
};
