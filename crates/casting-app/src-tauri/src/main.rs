// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use casting_core::{get_tool_config_dir, tool_config::setup_config_migrator, ToolConfig};
use std::fs;
use std::process::Command;
use std::sync::{Arc, Mutex};
use tauri::State;

/// State for managing Claude Code session
#[derive(Default)]
struct ClaudeState {
    is_first_message: Arc<Mutex<bool>>,
    system_prompt: Arc<Mutex<Option<String>>>,
    tool_name: Arc<Mutex<Option<String>>>,
}

#[tauri::command]
fn get_tool_config(tool_name: String) -> Result<ToolConfig, String> {
    let config_dir = get_tool_config_dir(&tool_name).map_err(|e| e.to_string())?;
    let config_path = config_dir.join("config.json");

    if !config_path.exists() {
        return Err(format!("Tool '{}' not found", tool_name));
    }

    let config_str = fs::read_to_string(&config_path).map_err(|e| e.to_string())?;
    let migrator = setup_config_migrator().map_err(|e| e.to_string())?;
    let config: ToolConfig = migrator
        .load_with_fallback("tool_config", &config_str)
        .map_err(|e| e.to_string())?;

    Ok(config)
}

#[tauri::command]
fn get_system_prompt(tool_name: &str) -> Result<String, String> {
    let config_dir = get_tool_config_dir(tool_name).map_err(|e| e.to_string())?;
    let prompt_path = config_dir.join("system_prompt.txt");

    if !prompt_path.exists() {
        return Err(format!("System prompt for '{}' not found", tool_name));
    }

    fs::read_to_string(&prompt_path).map_err(|e| e.to_string())
}

#[tauri::command]
fn init_claude_session(
    tool_name: String,
    state: State<'_, ClaudeState>,
) -> Result<String, String> {
    // Get system prompt and store it
    let system_prompt = get_system_prompt(&tool_name)?;

    {
        let mut prompt_guard = state.system_prompt.lock().unwrap();
        *prompt_guard = Some(system_prompt);
    }

    {
        let mut first_guard = state.is_first_message.lock().unwrap();
        *first_guard = true;
    }

    {
        let mut tool_guard = state.tool_name.lock().unwrap();
        *tool_guard = Some(tool_name);
    }

    eprintln!("✅ Claude session initialized");
    Ok("Session initialized".to_string())
}

#[tauri::command]
async fn send_message(
    message: String,
    state: State<'_, ClaudeState>,
) -> Result<String, String> {
    eprintln!("📤 Sending message: {:?}", message);

    // Get claude binary path
    let claude_path = std::env::var("HOME")
        .map(|home| format!("{}/.local/bin/claude", home))
        .unwrap_or_else(|_| "claude".to_string());

    // Check if this is the first message
    let is_first = {
        let first_guard = state.is_first_message.lock().unwrap();
        *first_guard
    };

    // Get tool name from state
    let tool_name = {
        let tool_guard = state.tool_name.lock().unwrap();
        tool_guard.clone().ok_or("Tool name not initialized")?
    };

    // Get tool-specific allowed tools (e.g. "Bash(kanri:*)")
    let allowed_tools = format!("Bash({}:*)", tool_name);

    let output = if is_first {
        // First message: use --system-prompt
        let system_prompt = {
            let prompt_guard = state.system_prompt.lock().unwrap();
            prompt_guard.clone().ok_or("System prompt not initialized")?
        };

        eprintln!("🚀 First message - using --system-prompt");
        eprintln!("🔒 Allowed tools: {}", allowed_tools);

        Command::new(&claude_path)
            .arg("-p")
            .arg("--system-prompt")
            .arg(&system_prompt)
            .arg("--allowed-tools")
            .arg(&allowed_tools)
            .arg(&message)
            .output()
            .map_err(|e| format!("Failed to execute claude: {}", e))?
    } else {
        // Subsequent messages: use --continue
        eprintln!("🔄 Continue mode");
        eprintln!("🔒 Allowed tools: {}", allowed_tools);

        Command::new(&claude_path)
            .arg("-p")
            .arg("--continue")
            .arg("--allowed-tools")
            .arg(&allowed_tools)
            .arg(&message)
            .output()
            .map_err(|e| format!("Failed to execute claude: {}", e))?
    };

    // Mark that we've sent the first message
    if is_first {
        let mut first_guard = state.is_first_message.lock().unwrap();
        *first_guard = false;
    }

    // Check exit status
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).to_string();
        eprintln!("❌ Claude failed: {}", stderr);
        return Err(format!("Claude failed: {}", stderr));
    }

    let response = String::from_utf8_lossy(&output.stdout).to_string();
    eprintln!("✅ Got response ({} bytes)", response.len());

    Ok(response)
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .manage(ClaudeState::default())
        .invoke_handler(tauri::generate_handler![
            get_tool_config,
            get_system_prompt,
            init_claude_session,
            send_message
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
