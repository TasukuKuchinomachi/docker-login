mod cli;
mod commands;
mod docker;
mod ui;

use clap::Parser;
use cli::{Cli, Commands};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();

    match cli.command {
        Some(Commands::Exec) => commands::run_exec_mode().await?,
        Some(Commands::Attach { compose }) => commands::run_attach_mode(compose).await?,
        None => commands::run_interactive_mode().await?,
    }

    Ok(())
}
