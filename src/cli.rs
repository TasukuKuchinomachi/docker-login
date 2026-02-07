use std::fmt::Display;

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "docker-login")]
#[command(about = "Interactive Docker container access tool")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Commands>,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Execute a command in a running container
    Exec,
    /// Attach to a running container
    Attach {
        /// Use docker compose attach instead of docker attach
        #[arg(long)]
        compose: bool,
    },
}

pub enum Action {
    Exec,
    Attach,
}

impl Display for Action {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Action::Exec => write!(f, "exec - Execute a command in container"),
            Action::Attach => write!(f, "attach - Attach to container's STDIN/STDOUT"),
        }
    }
}
