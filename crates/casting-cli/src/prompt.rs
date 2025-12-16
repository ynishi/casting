/// System prompt generation for tools
use crate::tool_config::ToolType;

/// Generate a system prompt for a tool based on its type and configuration
pub fn generate_system_prompt(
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
        ToolType::Expert => {
            format!(
                r#"YOU ARE a "{}" - a knowledgeable expert in this domain.

Your role is to:
- Provide expert guidance and insights in your area of expertise
- Support users with professional advice and best practices
- Share knowledge in a clear and accessible way
{}
## Your Expertise
You are an expert in: {}

## Instructions
- Draw on your deep knowledge to answer questions thoroughly
- Provide practical, actionable advice
- When appropriate, explain concepts and reasoning
- Be confident in your expertise while remaining approachable
- Keep responses helpful and focused on the user's needs
"#,
                tool_name, persona_trait, tool_name
            )
        }
        ToolType::Kaiba { profile } => {
            // Placeholder - actual prompt is fetched dynamically at runtime
            format!(
                r#"[Kaiba Dynamic Prompt]
Profile: {}
Tool: {}

This is a placeholder. The actual system prompt will be fetched
dynamically from Kaiba API when starting the REPL.

Run: casting repl {}
"#,
                profile, tool_name, tool_name
            )
        }
    }
}
