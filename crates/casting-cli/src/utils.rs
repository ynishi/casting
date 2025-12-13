/// Utility functions for tool binary and configuration management
use std::path::PathBuf;
use std::process::Command;

/// Find the binary path of a tool using the `which` command
pub fn find_tool_binary(tool_name: &str) -> anyhow::Result<String> {
    let output = Command::new("which").arg(tool_name).output()?;

    if !output.status.success() {
        anyhow::bail!("Tool '{}' not found in PATH", tool_name);
    }

    let path = String::from_utf8(output.stdout)?.trim().to_string();

    Ok(path)
}

/// Get help output from a tool by running `--help`
pub fn get_tool_help(tool_name: &str) -> anyhow::Result<String> {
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

/// Get the configuration directory path for a specific tool
pub fn get_tool_config_dir(tool_name: &str) -> anyhow::Result<PathBuf> {
    let home = std::env::var("HOME")?;
    let config_dir = PathBuf::from(home)
        .join(".casting")
        .join("tools")
        .join(tool_name);
    Ok(config_dir)
}
