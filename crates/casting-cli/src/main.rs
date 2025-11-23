use clap::{CommandFactory, Parser, Subcommand};
use clap_complete::{generate, Shell};
use serde::{Deserialize, Serialize};
use std::fs;
use std::io;
use std::path::PathBuf;
use std::process::Command;

#[derive(Debug, Serialize, Deserialize)]
struct ToolConfig {
    tool_name: String,
    bin_path: String,
    persona: Option<String>,
    created_at: String,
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
        /// Name of the CLI tool to wrap
        #[arg(value_name = "TOOL")]
        tool: String,

        /// Persona keyword (e.g., "akarui", "teineina")
        #[arg(long)]
        persona: Option<String>,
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
        Commands::Make { tool, persona } => {
            handle_make(tool, persona)?;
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
                let prompt_path = get_tool_config_dir(tool_name)?
                    .join("system_prompt.txt");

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

fn handle_list() -> anyhow::Result<()> {
    let home = std::env::var("HOME")?;
    let tools_dir = PathBuf::from(home).join(".casting").join("tools");

    if !tools_dir.exists() {
        println!("📭 No tools configured yet.");
        println!("\n💡 Create your first tool with: casting make <TOOL> --persona <KEYWORD>");
        return Ok(());
    }

    let entries = fs::read_dir(&tools_dir)?;
    let mut configs = Vec::new();

    for entry in entries {
        let entry = entry?;
        let path = entry.path();

        if path.is_dir() {
            let config_path = path.join("config.json");
            if config_path.exists() {
                let config_str = fs::read_to_string(&config_path)?;
                let config: ToolConfig = serde_json::from_str(&config_str)?;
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
        println!("    📍 Binary: {}", config.bin_path);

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

fn handle_make(tool_name: String, persona: Option<String>) -> anyhow::Result<()> {
    println!("✨ Creating tool configuration for: {}", tool_name);

    // 1. ツールの存在確認
    let bin_path = find_tool_binary(&tool_name)?;
    println!("📍 Found tool at: {}", bin_path);

    // 2. --help を取得
    let help_output = get_tool_help(&tool_name)?;
    println!("📖 Retrieved help information ({} bytes)", help_output.len());

    // 3. 出力ディレクトリを作成
    let output_dir = get_tool_config_dir(&tool_name)?;
    fs::create_dir_all(&output_dir)?;
    println!("📁 Created directory: {}", output_dir.display());

    // 4. config.json を生成
    let config = ToolConfig {
        tool_name: tool_name.clone(),
        bin_path: bin_path.clone(),
        persona: persona.clone(),
        created_at: chrono::Utc::now().to_rfc3339(),
    };
    let config_path = output_dir.join("config.json");
    fs::write(&config_path, serde_json::to_string_pretty(&config)?)?;

    // 5. help.txt を保存
    let help_path = output_dir.join("help.txt");
    fs::write(&help_path, &help_output)?;

    // 6. system_prompt.txt を生成
    let system_prompt = generate_system_prompt(&tool_name, &persona, &help_output);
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
    let output = Command::new("which")
        .arg(tool_name)
        .output()?;

    if !output.status.success() {
        anyhow::bail!("Tool '{}' not found in PATH", tool_name);
    }

    let path = String::from_utf8(output.stdout)?
        .trim()
        .to_string();

    Ok(path)
}

fn get_tool_help(tool_name: &str) -> anyhow::Result<String> {
    let output = Command::new(tool_name)
        .arg("--help")
        .output()?;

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
) -> String {
    let persona_trait = if let Some(p) = persona {
        format!("- Your personality: {} (be {} in your responses)\n", p, p)
    } else {
        String::new()
    };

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
