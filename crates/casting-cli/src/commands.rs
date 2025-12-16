/// Command handlers for CLI operations
use crate::api::{fetch_api_spec, format_api_spec_as_help};
use crate::cli::{Cli, TypeArg};
use crate::prompt::generate_system_prompt;
use crate::tool_config::{setup_config_migrator, ToolConfig, ToolType};
use crate::utils::{
    find_tool_binary, generate_unique_aliases, get_tool_config_dir, get_tool_help,
    resolve_tool_name,
};
use clap::CommandFactory;
use clap_complete::{generate, Shell};
use std::fs;
use std::io;
use std::path::PathBuf;
use std::process::Command;

/// Detected type result with additional info
enum DetectedType {
    Cli { bin_path: String },
    Api { spec_url: String, base_url: String },
    Expert,
    Kaiba { profile: String },
}

/// Detect tool type based on arguments and heuristics
fn detect_tool_type(
    name: &str,
    explicit_type: Option<TypeArg>,
    spec: Option<String>,
    base_url: Option<String>,
    profile: Option<String>,
) -> anyhow::Result<(DetectedType, String)> {
    // 1. Explicit --type takes priority
    if let Some(type_arg) = explicit_type {
        match type_arg {
            TypeArg::Api => {
                let spec_url = spec
                    .ok_or_else(|| anyhow::anyhow!("--type api requires --spec and --base-url"))?;
                let base_url_str = base_url
                    .ok_or_else(|| anyhow::anyhow!("--type api requires --spec and --base-url"))?;
                println!("🔧 Type: API (explicit --type)");
                let api_spec = fetch_api_spec(&spec_url)?;
                let help = format_api_spec_as_help(&api_spec);
                return Ok((
                    DetectedType::Api {
                        spec_url,
                        base_url: base_url_str,
                    },
                    help,
                ));
            }
            TypeArg::Cli => {
                println!("🔧 Type: CLI (explicit --type)");
                let bin_path = find_tool_binary(name)?;
                let help = get_tool_help(name)?;
                return Ok((DetectedType::Cli { bin_path }, help));
            }
            TypeArg::Expert => {
                println!("🔧 Type: Expert (explicit --type)");
                return Ok((DetectedType::Expert, String::new()));
            }
            TypeArg::Kaiba => {
                let profile_name = profile
                    .ok_or_else(|| anyhow::anyhow!("--type kaiba requires --profile <NAME>"))?;
                println!("🔧 Type: Kaiba (explicit --type)");
                println!("🧠 Profile: {}", profile_name);
                // Verify kaiba CLI is available
                if Command::new("kaiba").arg("--version").output().is_err() {
                    anyhow::bail!(
                        "kaiba CLI not found. Install with: cargo install --path crates/kaiba-cli"
                    );
                }
                return Ok((
                    DetectedType::Kaiba {
                        profile: profile_name,
                    },
                    String::new(),
                ));
            }
        }
    }

    // 2. --spec provided → API
    if let (Some(spec_url), Some(base_url_str)) = (spec, base_url) {
        println!("🔍 Detected: API (--spec provided)");
        let api_spec = fetch_api_spec(&spec_url)?;
        let help = format_api_spec_as_help(&api_spec);
        return Ok((
            DetectedType::Api {
                spec_url,
                base_url: base_url_str,
            },
            help,
        ));
    }

    // 3. Multi-word name → Expert
    if name.contains(' ') {
        println!("🔍 Detected: Expert (multi-word name)");
        return Ok((DetectedType::Expert, String::new()));
    }

    // 4. Single word → try CLI, fallback to Expert
    println!("🔍 Detecting type for '{}'...", name);
    match find_tool_binary(name) {
        Ok(bin_path) => {
            match get_tool_help(name) {
                Ok(help) => {
                    println!("✓ Found CLI tool at: {}", bin_path);
                    Ok((DetectedType::Cli { bin_path }, help))
                }
                Err(_) => {
                    // Binary found but no help - still treat as CLI
                    println!("✓ Found CLI tool at: {} (no help available)", bin_path);
                    Ok((DetectedType::Cli { bin_path }, String::new()))
                }
            }
        }
        Err(_) => {
            println!("✗ '{}' not found as CLI tool", name);
            println!("✓ Registering as Expert");
            Ok((DetectedType::Expert, String::new()))
        }
    }
}

/// Handle the `make` command - create a new tool configuration
pub fn handle_make(
    tool_name: String,
    persona: Option<String>,
    explicit_type: Option<TypeArg>,
    spec: Option<String>,
    base_url: Option<String>,
    profile: Option<String>,
) -> anyhow::Result<()> {
    println!("✨ Creating configuration for: {}", tool_name);
    println!();

    // 1. Detect or use explicit type
    let (detected, help_output) =
        detect_tool_type(&tool_name, explicit_type, spec, base_url, profile)?;

    let (tool_type, type_label) = match detected {
        DetectedType::Cli { bin_path } => (ToolType::Cli { bin_path }, "CLI"),
        DetectedType::Api { spec_url, base_url } => (ToolType::Api { spec_url, base_url }, "API"),
        DetectedType::Expert => (ToolType::Expert, "Expert"),
        DetectedType::Kaiba { profile } => (ToolType::Kaiba { profile }, "Kaiba"),
    };

    if !help_output.is_empty() {
        println!("📖 Retrieved documentation ({} bytes)", help_output.len());
    }

    // 2. Create output directory
    let output_dir = get_tool_config_dir(&tool_name)?;
    fs::create_dir_all(&output_dir)?;

    // 3. Generate aliases for multi-word names (especially Expert types)
    let aliases = generate_unique_aliases(&tool_name)?;

    // 4. Generate config.json (save as V3 format with version)
    let config = ToolConfig {
        tool_name: tool_name.clone(),
        tool_type: tool_type.clone(),
        persona: persona.clone(),
        aliases: aliases.clone(),
        created_at: chrono::Utc::now().to_rfc3339(),
    };

    let migrator = setup_config_migrator()?;
    let config_json = migrator.save_domain("tool_config", config)?;

    let config_path = output_dir.join("config.json");
    fs::write(&config_path, config_json)?;

    // 5. Save help.txt (even if empty for Expert)
    let help_path = output_dir.join("help.txt");
    fs::write(&help_path, &help_output)?;

    // 6. Generate system_prompt.txt
    let system_prompt = generate_system_prompt(&tool_name, &persona, &help_output, &tool_type);
    let prompt_path = output_dir.join("system_prompt.txt");
    fs::write(&prompt_path, &system_prompt)?;

    // 7. Summary output
    println!();
    println!("┌─────────────────────────────────────────");
    println!("│ ✅ Registered: {} ({})", tool_name, type_label);
    if let Some(ref p) = persona {
        println!("│ 🎭 Persona: {}", p);
    }
    match &tool_type {
        ToolType::Cli { bin_path } => {
            println!("│ 📍 Binary: {}", bin_path);
        }
        ToolType::Api { base_url, .. } => {
            println!("│ 🌐 Base URL: {}", base_url);
        }
        ToolType::Expert => {
            println!("│ 💡 Generic expertise persona");
        }
        ToolType::Kaiba { profile } => {
            println!("│ 🧠 Kaiba Profile: {}", profile);
            println!("│ 💡 Dynamic prompt from Kaiba API");
        }
    }
    if !aliases.is_empty() {
        println!("│ 🏷️  Aliases: {}", aliases.join(", "));
    }
    println!("│ 📁 {}", output_dir.display());
    println!("└─────────────────────────────────────────");
    println!();
    if !aliases.is_empty() {
        println!("💡 Run: casting repl {} (or \"{}\")", aliases[0], tool_name);
    } else {
        println!("💡 Run: casting repl \"{}\"", tool_name);
    }

    Ok(())
}

/// Handle the `list` command - list all configured tools
pub fn handle_list() -> anyhow::Result<()> {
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
                println!("    💻 Type: CLI");
                println!("    📍 Binary: {}", bin_path);
            }
            ToolType::Api { spec_url, base_url } => {
                println!("    🌐 Type: API");
                println!("    📍 Base URL: {}", base_url);
                println!("    📄 Spec: {}", spec_url);
            }
            ToolType::Expert => {
                println!("    🧠 Type: Expert");
            }
            ToolType::Kaiba { profile } => {
                println!("    🧠 Type: Kaiba");
                println!("    📍 Profile: {}", profile);
            }
        }

        if !config.aliases.is_empty() {
            println!("    🏷️  Aliases: {}", config.aliases.join(", "));
        }

        // 日時を見やすくフォーマット
        if let Ok(dt) = chrono::DateTime::parse_from_rfc3339(&config.created_at) {
            println!("    📅 Created: {}", dt.format("%Y-%m-%d %H:%M:%S"));
        } else {
            println!("    📅 Created: {}", config.created_at);
        }
        println!();
    }

    println!("💡 Use with: casting repl <TOOL> (or alias)");

    Ok(())
}

/// Handle the `repl` command - start a REPL session with Claude Code
pub fn handle_repl(tool: Option<String>) -> anyhow::Result<()> {
    let mut cmd = Command::new("claude");

    if let Some(ref input_name) = tool {
        // Try to resolve alias to actual tool name
        let tool_name = resolve_tool_name(input_name)?.unwrap_or_else(|| input_name.clone());

        if &tool_name != input_name {
            println!("🔗 Resolved alias '{}' → '{}'", input_name, tool_name);
        }
        println!("🎬 Starting REPL for: {}", tool_name);

        // Load config to check tool type
        let config_path = get_tool_config_dir(&tool_name)?.join("config.json");

        if !config_path.exists() {
            anyhow::bail!(
                "Tool '{}' is not configured. Run: casting make \"{}\"",
                input_name,
                input_name
            );
        }

        let config_str = fs::read_to_string(&config_path)?;
        let migrator = setup_config_migrator()?;
        let config: ToolConfig = migrator.load_with_fallback("tool_config", &config_str)?;

        // Get system prompt based on tool type
        let system_prompt = match &config.tool_type {
            ToolType::Kaiba { profile } => {
                // Dynamic prompt from Kaiba API
                println!(
                    "🧠 Fetching dynamic prompt from Kaiba (profile: {})...",
                    profile
                );

                let output = Command::new("kaiba")
                    .args(["prompt", "-f", "casting", "-p", profile, "-m"])
                    .output()
                    .map_err(|e| {
                        anyhow::anyhow!("Failed to run kaiba CLI: {}. Is it installed?", e)
                    })?;

                if !output.status.success() {
                    let stderr = String::from_utf8_lossy(&output.stderr);
                    anyhow::bail!("kaiba prompt failed: {}", stderr);
                }

                let prompt = String::from_utf8(output.stdout)
                    .map_err(|e| anyhow::anyhow!("Invalid UTF-8 from kaiba: {}", e))?;

                println!("✓ Loaded dynamic prompt ({} bytes)", prompt.len());
                prompt
            }
            _ => {
                // Static prompt from file
                let prompt_path = get_tool_config_dir(&tool_name)?.join("system_prompt.txt");
                let prompt = fs::read_to_string(&prompt_path)?;
                println!("📝 Loaded system prompt from: {}", prompt_path.display());
                prompt
            }
        };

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

/// Handle the `completion` command - generate shell completion scripts
pub fn handle_completion(shell: Shell) -> anyhow::Result<()> {
    let mut cmd = Cli::command();
    let name = cmd.get_name().to_string();
    generate(shell, &mut cmd, name, &mut io::stdout());
    Ok(())
}
