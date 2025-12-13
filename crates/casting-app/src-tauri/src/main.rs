// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use casting_core::{get_tool_config_dir, tool_config::setup_config_migrator, ToolConfig};
use std::fs;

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
fn get_system_prompt(tool_name: String) -> Result<String, String> {
    let config_dir = get_tool_config_dir(&tool_name).map_err(|e| e.to_string())?;
    let prompt_path = config_dir.join("system_prompt.txt");

    if !prompt_path.exists() {
        return Err(format!("System prompt for '{}' not found", tool_name));
    }

    fs::read_to_string(&prompt_path).map_err(|e| e.to_string())
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .invoke_handler(tauri::generate_handler![get_tool_config, get_system_prompt])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
