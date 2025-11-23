# Casting - Project Overview

## 🎬 Concept

**"Cast a Persona onto your CLI"**

A wrapper tool that overlays an AI-driven "personality layer" onto existing CLI tools (`kanri`, `git`, `docker`, etc.). Not just a chatbot, but a "digital actor" that deeply understands tool functionality and supports, executes, and enhances user operations as a character.

## 🎯 Project Goals

1. **Personify CLI**: Give personality to mundane CLI tools, providing an interactive and enjoyable experience
2. **Ease the Learning Curve**: Enable natural language operation of complex commands

## 🔧 Installation & Compilation

### Prerequisites

- Rust toolchain (1.70 or later)
- Claude CLI (`claude` command available in PATH)

### Compilation

```bash
# Build in release mode
cargo build --release

# The binary will be available at:
# ./target/release/casting
```

### Installation

```bash
# Install to ~/.cargo/bin/
cargo install --path crates/casting-cli

# Verify installation
casting --help
```

## 🏗️ Architecture Overview

```
┌─────────────────────────────────────────┐
│  User                                    │
└────────────┬────────────────────────────┘
             │
             ▼
┌─────────────────────────────────────────┐
│  Casting CLI (casting)                   │
│  - Generate Tool Configuration           │
│  - Create System Prompt with Persona     │
│  - Launch Claude CLI                     │
└────────────┬────────────────────────────┘
             │
             ▼
┌─────────────────────────────────────────┐
│  Claude CLI (REPL Mode)                  │
│  + Persona-Enhanced System Prompt        │
│  + Tool Help Information                 │
│  + Standard Bash Tool for Execution      │
└─────────────────────────────────────────┘
             │
             ▼
┌─────────────────────────────────────────┐
│  Original CLI Tools (git, kanri, etc.)   │
│  - Executed via Claude CLI's Bash tool   │
└─────────────────────────────────────────┘
```

## 📦 Workspace Structure

### `crates/casting-cli`
- Main CLI tool (`casting` command)
- Subcommand implementations:
  - `casting make` - Tool configuration generation
  - `casting repl` - Claude CLI launch with persona
  - `casting list` - List configured tools

## 🚀 Use Cases

### Basic Flow

1. **Generate Tool Configuration**
   ```bash
   casting make git --persona teineina
   ```
   This creates a configuration in `~/.casting/tools/git/` with:
   - `config.json` - Tool metadata
   - `help.txt` - Cached help output from `git --help`
   - `system_prompt.txt` - Generated persona prompt

2. **Launch Claude CLI with Persona**
   ```bash
   casting repl git
   ```
   This starts Claude CLI with the configured persona and tool information via `--system-prompt`.

3. **Interact with Persona-Enhanced Claude CLI**
   The persona-infused Claude CLI will:
   - Understand the tool's commands and options (from help.txt)
   - Respond with the configured personality (e.g., "teineina" for polite/gentle)
   - Help you use the tool in natural language
   - Execute commands through Claude CLI's standard Bash tool

   Example session:
   ```
   > Help me create a new branch for a feature

   [Persona responds in character with personality "teineina"]
   I'll help you create a new branch. What would you like to name it?

   > feature/user-auth

   [Uses Bash tool to execute: git checkout -b feature/user-auth]
   ```

## 🎨 Persona System

### Current Implementation (MVP)

Personas are specified as **keywords** (e.g., "teineina", "akarui") when creating a tool configuration:

```bash
casting make git --persona teineina
```

The system generates a `system_prompt.txt` that includes:
- The persona keyword as a personality trait
- Tool name and help information
- Instructions for embodying the tool as a helpful character

Generated prompt structure:
```
YOU ARE a Persona who represents the `<tool>` tool.

Your role is to:
- Embody the tool as a helpful character
- Support users in a friendly and approachable way
- Translate technical outputs into conversational language
- Your personality: <keyword> (be <keyword> in your responses)

## Tool Information
The tool you represent is `<tool>`.

Available commands and options:
<help output>
```

### Future: Rich Persona Definitions

Future versions may support Markdown-based persona definitions with:
- **Profile**: Name, role, detailed personality
- **Speech Pattern**: Sentence endings, emotional expressions
- **Vocabulary Mapping**: Transform technical terms into character-specific expressions
- **Behavior**: Error reactions, success messages, etc.