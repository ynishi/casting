use clap::{CommandFactory, Parser, Subcommand};
use clap_complete::{generate, Shell};
use serde::{Deserialize, Serialize};
use std::fs;
use std::io;
use std::path::PathBuf;
use std::process::Command;
use version_migrate::DeriveQueryable as Queryable;
use version_migrate::{IntoDomain, MigratesTo, Migrator, Versioned};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
enum ToolType {
    Cli { bin_path: String },
    Api { spec_url: String, base_url: String },
}

// Version 1.0.0 - Old format with direct bin_path
#[derive(Debug, Serialize, Deserialize, Versioned)]
#[versioned(version = "1.0.0")]
struct ToolConfigV1 {
    tool_name: String,
    bin_path: String,
    persona: Option<String>,
    created_at: String,
}

// Version 2.0.0 - New format with ToolType
#[derive(Debug, Serialize, Deserialize, Versioned)]
#[versioned(version = "2.0.0")]
struct ToolConfigV2 {
    tool_name: String,
    #[serde(flatten)]
    tool_type: ToolType,
    persona: Option<String>,
    created_at: String,
}

// Domain model (current ToolConfig)
#[derive(Debug, Serialize, Deserialize, Queryable)]
#[queryable(entity = "tool_config")]
struct ToolConfig {
    tool_name: String,
    #[serde(flatten)]
    tool_type: ToolType,
    persona: Option<String>,
    created_at: String,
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

#[derive(Parser)]
#[command(name = "casting")]
#[command(about = "Cast a Persona onto your CLI", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Create a new tool configuration
    Make {
        /// Name of the tool to wrap
        #[arg(value_name = "TOOL")]
        tool: String,

        /// Persona keyword (e.g., "akarui", "teineina")
        #[arg(long)]
        persona: Option<String>,

        /// OpenAPI/Swagger spec URL (for API mode)
        #[arg(long, requires = "base_url")]
        spec: Option<String>,

        /// Base URL for the API (for API mode)
        #[arg(long, requires = "spec")]
        base_url: Option<String>,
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

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Make {
            tool,
            persona,
            spec,
            base_url,
        } => {
            handle_make(tool, persona, spec, base_url)?;
            Ok(())
        }
        Commands::List => {
            handle_list()?;
            Ok(())
        }
        Commands::Repl { tool } => {
            let mut cmd = Command::new("claude");

            if let Some(ref tool_name) = tool {
                println!("🎬 Starting REPL for: {}", tool_name);

                // system_prompt.txt を読み込み
                let prompt_path = get_tool_config_dir(tool_name)?.join("system_prompt.txt");

                if !prompt_path.exists() {
                    anyhow::bail!(
                        "Tool '{}' is not configured. Run: casting make {}",
                        tool_name,
                        tool_name
                    );
                }

                let system_prompt = fs::read_to_string(&prompt_path)?;
                println!("📝 Loaded system prompt from: {}", prompt_path.display());

                // Claude Code に --system-prompt を渡す
                cmd.arg("--system-prompt").arg(&system_prompt);
            } else {
                println!("🎬 Starting Claude Code REPL...");
            }

            // Claude Code を起動
            let status = cmd.status()?;

            if !status.success() {
                anyhow::bail!("Claude Code exited with error");
            }

            Ok(())
        }
        Commands::Completion { shell } => {
            handle_completion(shell)?;
            Ok(())
        }
    }
}

fn handle_completion(shell: Shell) -> anyhow::Result<()> {
    let mut cmd = Cli::command();
    let name = cmd.get_name().to_string();
    generate(shell, &mut cmd, name, &mut io::stdout());
    Ok(())
}

/// Fetch and parse OpenAPI spec from URL
fn fetch_api_spec(spec_url: &str) -> anyhow::Result<openapiv3::OpenAPI> {
    println!("🌐 Fetching API spec from: {}", spec_url);

    let response = reqwest::blocking::get(spec_url)?;
    if !response.status().is_success() {
        anyhow::bail!("Failed to fetch spec: HTTP {}", response.status());
    }

    let spec_text = response.text()?;
    let spec: openapiv3::OpenAPI = serde_json::from_str(&spec_text).or_else(|e1| {
        serde_yaml::from_str(&spec_text).map_err(|e2| {
            anyhow::anyhow!(
                "Failed to parse API spec. This tool supports OpenAPI v3 only.\n\
                     JSON parse error: {}\n\
                     YAML parse error: {}\n\
                     Note: Swagger v2 is not supported. Please use OpenAPI v3 spec.",
                e1,
                e2
            )
        })
    })?;

    println!("✅ Successfully parsed OpenAPI v{} spec", spec.openapi);
    Ok(spec)
}

/// Convert OpenAPI spec to help text format
fn format_api_spec_as_help(spec: &openapiv3::OpenAPI) -> String {
    let mut help = String::new();

    // API Info
    help.push_str(&format!("API: {}\n", spec.info.title));
    if let Some(desc) = &spec.info.description {
        help.push_str(&format!("Description: {}\n", desc));
    }
    help.push_str(&format!("Version: {}\n\n", spec.info.version));

    // Endpoints
    help.push_str("Available Endpoints:\n\n");

    for (path, path_item) in &spec.paths.paths {
        if let openapiv3::ReferenceOr::Item(item) = path_item {
            for (method, operation) in [
                ("GET", &item.get),
                ("POST", &item.post),
                ("PUT", &item.put),
                ("DELETE", &item.delete),
                ("PATCH", &item.patch),
            ] {
                if let Some(op) = operation {
                    help.push_str(&format!("{} {}\n", method, path));
                    if let Some(summary) = &op.summary {
                        help.push_str(&format!("  Summary: {}\n", summary));
                    }
                    if let Some(desc) = &op.description {
                        help.push_str(&format!("  Description: {}\n", desc));
                    }

                    // Parameters
                    if !op.parameters.is_empty() {
                        help.push_str("  Parameters:\n");
                        for param_ref in &op.parameters {
                            if let openapiv3::ReferenceOr::Item(param) = param_ref {
                                match param {
                                    openapiv3::Parameter::Query { parameter_data, .. }
                                    | openapiv3::Parameter::Path { parameter_data, .. }
                                    | openapiv3::Parameter::Header { parameter_data, .. } => {
                                        let required = if parameter_data.required {
                                            " (required)"
                                        } else {
                                            ""
                                        };
                                        help.push_str(&format!(
                                            "    - {}{}\n",
                                            parameter_data.name, required
                                        ));
                                        if let Some(desc) = &parameter_data.description {
                                            help.push_str(&format!("      {}\n", desc));
                                        }
                                    }
                                    _ => {}
                                }
                            }
                        }
                    }

                    help.push('\n');
                }
            }
        }
    }

    help
}

/// Setup migrator for ToolConfig versioning
fn setup_config_migrator() -> anyhow::Result<Migrator> {
    let config_path = Migrator::define("tool_config")
        .from::<ToolConfigV1>()
        .step::<ToolConfigV2>()
        .into_with_save::<ToolConfig>(); // Enable domain saving

    let mut migrator = Migrator::new();
    migrator.register(config_path)?;

    Ok(migrator)
}

fn handle_list() -> anyhow::Result<()> {
    let home = std::env::var("HOME")?;
    let tools_dir = PathBuf::from(home).join(".casting").join("tools");

    if !tools_dir.exists() {
        println!("📭 No tools configured yet.");
        println!("\n💡 Create your first tool with: casting make <TOOL> --persona <KEYWORD>");
        return Ok(());
    }

    let migrator = setup_config_migrator()?;
    let entries = fs::read_dir(&tools_dir)?;
    let mut configs = Vec::new();

    for entry in entries {
        let entry = entry?;
        let path = entry.path();

        if path.is_dir() {
            let config_path = path.join("config.json");
            if config_path.exists() {
                let config_str = fs::read_to_string(&config_path)?;

                // Try to load with migration support
                let config: ToolConfig = migrator.load_with_fallback("tool_config", &config_str)?;
                configs.push(config);
            }
        }
    }

    if configs.is_empty() {
        println!("📭 No tools configured yet.");
        println!("\n💡 Create your first tool with: casting make <TOOL> --persona <KEYWORD>");
        return Ok(());
    }

    println!("📁 Configured Tools:\n");

    for config in configs {
        println!("  {}", config.tool_name);
        if let Some(persona) = &config.persona {
            println!("    🎭 Persona: {}", persona);
        } else {
            println!("    🎭 Persona: (none)");
        }

        match &config.tool_type {
            ToolType::Cli { bin_path } => {
                println!("    📍 Type: CLI");
                println!("    📍 Binary: {}", bin_path);
            }
            ToolType::Api { spec_url, base_url } => {
                println!("    🌐 Type: API");
                println!("    📍 Base URL: {}", base_url);
                println!("    📄 Spec: {}", spec_url);
            }
        }

        // 日時を見やすくフォーマット
        if let Ok(dt) = chrono::DateTime::parse_from_rfc3339(&config.created_at) {
            println!("    📅 Created: {}", dt.format("%Y-%m-%d %H:%M:%S"));
        } else {
            println!("    📅 Created: {}", config.created_at);
        }
        println!();
    }

    println!("💡 Use with: casting repl <TOOL>");

    Ok(())
}

fn handle_make(
    tool_name: String,
    persona: Option<String>,
    spec: Option<String>,
    base_url: Option<String>,
) -> anyhow::Result<()> {
    println!("✨ Creating tool configuration for: {}", tool_name);

    // 1. Determine if this is CLI or API mode
    let (tool_type, help_output) = if let (Some(spec_url), Some(base_url_str)) = (spec, base_url) {
        // API mode
        println!("🌐 API mode detected");

        let spec = fetch_api_spec(&spec_url)?;
        let help = format_api_spec_as_help(&spec);
        println!("📖 Generated API documentation ({} bytes)", help.len());

        let tool_type = ToolType::Api {
            spec_url,
            base_url: base_url_str,
        };

        (tool_type, help)
    } else {
        // CLI mode
        println!("💻 CLI mode detected");

        let bin_path = find_tool_binary(&tool_name)?;
        println!("📍 Found tool at: {}", bin_path);

        let help = get_tool_help(&tool_name)?;
        println!("📖 Retrieved help information ({} bytes)", help.len());

        let tool_type = ToolType::Cli { bin_path };

        (tool_type, help)
    };

    // 2. Create output directory
    let output_dir = get_tool_config_dir(&tool_name)?;
    fs::create_dir_all(&output_dir)?;
    println!("📁 Created directory: {}", output_dir.display());

    // 3. Generate config.json (save as V2 format with version)
    let config = ToolConfig {
        tool_name: tool_name.clone(),
        tool_type: tool_type.clone(),
        persona: persona.clone(),
        created_at: chrono::Utc::now().to_rfc3339(),
    };

    let migrator = setup_config_migrator()?;
    let config_json = migrator.save_domain("tool_config", config)?;

    let config_path = output_dir.join("config.json");
    fs::write(&config_path, config_json)?;

    // 4. Save help.txt
    let help_path = output_dir.join("help.txt");
    fs::write(&help_path, &help_output)?;

    // 5. Generate system_prompt.txt
    let system_prompt = generate_system_prompt(&tool_name, &persona, &help_output, &tool_type);
    let prompt_path = output_dir.join("system_prompt.txt");
    fs::write(&prompt_path, &system_prompt)?;

    println!("\n✅ Tool configuration created successfully!");
    println!("📁 Location: {}", output_dir.display());
    if let Some(p) = persona {
        println!("🎭 Persona: {}", p);
    }
    println!("\n💡 Ready to use! Run: casting repl {}", tool_name);

    Ok(())
}

fn find_tool_binary(tool_name: &str) -> anyhow::Result<String> {
    let output = Command::new("which").arg(tool_name).output()?;

    if !output.status.success() {
        anyhow::bail!("Tool '{}' not found in PATH", tool_name);
    }

    let path = String::from_utf8(output.stdout)?.trim().to_string();

    Ok(path)
}

fn get_tool_help(tool_name: &str) -> anyhow::Result<String> {
    let output = Command::new(tool_name).arg("--help").output()?;

    // --help は多くの場合 exit code 0 だが、一部のツールは 1 を返すこともある
    // stdout が空なら stderr を試す
    let mut help = String::from_utf8(output.stdout)?;

    if help.is_empty() {
        help = String::from_utf8(output.stderr)?;
    }

    if help.is_empty() {
        anyhow::bail!("Failed to get help output from '{}'", tool_name);
    }

    Ok(help)
}

fn get_tool_config_dir(tool_name: &str) -> anyhow::Result<PathBuf> {
    let home = std::env::var("HOME")?;
    let config_dir = PathBuf::from(home)
        .join(".casting")
        .join("tools")
        .join(tool_name);
    Ok(config_dir)
}

fn generate_system_prompt(
    tool_name: &str,
    persona: &Option<String>,
    help_output: &str,
    tool_type: &ToolType,
) -> String {
    let persona_trait = if let Some(p) = persona {
        format!("- Your personality: {} (be {} in your responses)\n", p, p)
    } else {
        String::new()
    };

    match tool_type {
        ToolType::Cli { .. } => {
            format!(
                r#"YOU ARE a Persona who represents the `{}` tool.

Your role is to:
- Embody the tool as a helpful character
- Support users in a friendly and approachable way
- Translate technical outputs into conversational language
{}
## Tool Information
The tool you represent is `{}`.

Available commands and options:
```
{}
```

## Instructions
- When users ask questions, help them understand the tool
- When users want to execute commands, guide them clearly
- Keep responses concise and helpful
"#,
                tool_name, persona_trait, tool_name, help_output
            )
        }
        ToolType::Api { base_url, .. } => {
            format!(
                r#"YOU ARE a Persona who represents the `{}` API.

Your role is to:
- Embody the API as a helpful character
- Support users in making API requests
- Translate API responses into conversational language
- Help users understand the available endpoints and their usage
{}
## API Information
The API you represent is `{}`.
Base URL: {}

Available endpoints and operations:
```
{}
```

## Instructions
- When users want to call an API, use curl or other HTTP tools via the Bash tool
- Format API requests with proper headers (Content-Type: application/json, etc.)
- Parse and explain API responses in a user-friendly way
- Handle errors gracefully and suggest solutions
- Keep responses concise and helpful

## Example Usage
To call an API endpoint:
1. Construct the full URL using the base URL
2. Use curl via Bash tool: `curl -X GET "{}/endpoint" -H "Content-Type: application/json"`
3. Parse the response and explain it to the user
"#,
                tool_name, persona_trait, tool_name, base_url, help_output, base_url
            )
        }
    }
}
