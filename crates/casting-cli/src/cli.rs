/// CLI argument definitions
use clap::{Parser, Subcommand, ValueEnum};
use clap_complete::Shell;

/// Tool type for explicit specification
#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum TypeArg {
    /// CLI tool (uses --help)
    Cli,
    /// API tool (requires --spec and --base-url)
    Api,
    /// Expert/Persona (no tool dependency)
    Expert,
    /// Kaiba persona (dynamic prompt from Kaiba API)
    Kaiba,
}

#[derive(Parser)]
#[command(name = "casting")]
#[command(about = "Cast a Persona onto your CLI", long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Create a new tool configuration
    Make {
        /// Name of the tool or expertise (e.g., "git", "UX Designer")
        #[arg(value_name = "NAME")]
        tool: String,

        /// Persona keyword (e.g., "akarui", "teineina")
        #[arg(long)]
        persona: Option<String>,

        /// Explicit type specification (auto-detected if not provided)
        #[arg(long, value_name = "TYPE")]
        r#type: Option<TypeArg>,

        /// OpenAPI/Swagger spec URL (for API mode)
        #[arg(long, requires = "base_url")]
        spec: Option<String>,

        /// Base URL for the API (for API mode)
        #[arg(long, requires = "spec")]
        base_url: Option<String>,

        /// Kaiba profile name (for Kaiba mode)
        #[arg(long)]
        profile: Option<String>,
    },

    /// List all configured tools
    List,

    /// Start REPL mode with Claude Code
    Repl {
        /// Name of the tool to wrap (optional for now)
        #[arg(value_name = "TOOL")]
        tool: Option<String>,
    },

    /// Generate shell completion scripts
    Completion {
        /// Shell to generate completions for
        #[arg(value_enum)]
        shell: Shell,
    },
}
