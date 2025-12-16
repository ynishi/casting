use casting_cli::{handle_completion, handle_list, handle_make, handle_repl, Cli, Commands};
use clap::Parser;

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Make {
            tool,
            persona,
            r#type,
            spec,
            base_url,
            profile,
        } => handle_make(tool, persona, r#type, spec, base_url, profile),
        Commands::List => handle_list(),
        Commands::Repl { tool } => handle_repl(tool),
        Commands::Completion { shell } => handle_completion(shell),
    }
}
