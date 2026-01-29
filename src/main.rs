use std::fmt::Display;

use clap::{Parser, Subcommand};
use dialoguer::{Input, Select, theme::ColorfulTheme};

mod docker;
use docker::container::Container as DockerContainer;
use docker::docker_engine::Client as DockerEngineClient;
use docker::docker_engine::api::ContainerAPI;

#[derive(Parser)]
#[command(name = "docker-login")]
#[command(about = "Interactive Docker container access tool")]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// Execute a command in a running container
    Exec,
    /// Attach to a running container
    Attach {
        /// Use docker compose attach instead of docker attach
        #[arg(long)]
        compose: bool,
    },
}

enum Action {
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

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();

    match cli.command {
        Some(Commands::Exec) => {
            run_exec_mode().await?;
        }
        Some(Commands::Attach { compose }) => {
            run_attach_mode(compose).await?;
        }
        None => {
            run_interactive_mode().await?;
        }
    }

    Ok(())
}

async fn run_interactive_mode() -> Result<(), Box<dyn std::error::Error>> {
    let containers = collect_containers().await?;
    let selected_container = select_container(&containers)?;
    let action = select_action()?;

    match action {
        Action::Exec => {
            let exec_command = input_exec_command()?;
            run_docker_exec(&containers[selected_container], &exec_command)?;
        }
        Action::Attach => {
            let container = &containers[selected_container];
            let compose_info = container.compose_info();
            if compose_info.is_compose_container() {
                let use_compose = select_attach_mode()?;
                if use_compose {
                    run_docker_compose_attach(container)?;
                } else {
                    run_docker_attach(container)?;
                }
            } else {
                run_docker_attach(container)?;
            }
        }
    }

    Ok(())
}

async fn run_exec_mode() -> Result<(), Box<dyn std::error::Error>> {
    let containers = collect_containers().await?;
    let selected_container = select_container(&containers)?;
    let exec_command = input_exec_command()?;
    run_docker_exec(&containers[selected_container], &exec_command)?;
    Ok(())
}

async fn run_attach_mode(use_compose: bool) -> Result<(), Box<dyn std::error::Error>> {
    let containers = collect_containers().await?;
    let selected_container = select_container(&containers)?;
    let container = &containers[selected_container];

    if use_compose {
        let compose_info = container.compose_info();
        if !compose_info.is_compose_container() {
            eprintln!("Error: This container is not a Docker Compose container");
            return Ok(());
        }
        run_docker_compose_attach(container)?;
    } else {
        run_docker_attach(container)?;
    }

    Ok(())
}

fn select_container(containers: &[DockerContainer]) -> Result<usize, Box<dyn std::error::Error>> {
    let selection = Select::with_theme(&ColorfulTheme::default())
        .with_prompt("Select a container")
        .items(containers)
        .default(0)
        .interact()?;
    Ok(selection)
}

fn select_action() -> Result<Action, Box<dyn std::error::Error>> {
    let actions = vec![Action::Exec, Action::Attach];
    let selection = Select::with_theme(&ColorfulTheme::default())
        .with_prompt("Select action")
        .items(&actions)
        .default(0)
        .interact()?;
    Ok(if selection == 0 { Action::Exec } else { Action::Attach })
}

fn select_attach_mode() -> Result<bool, Box<dyn std::error::Error>> {
    let options = vec!["docker attach", "docker compose attach"];
    let selection = Select::with_theme(&ColorfulTheme::default())
        .with_prompt("Select attach mode")
        .items(&options)
        .default(0)
        .interact()?;
    Ok(selection == 1)
}

fn input_exec_command() -> Result<String, Box<dyn std::error::Error>> {
    let exec_command: String = Input::new()
        .with_prompt("exec command?")
        .default(String::from("ash"))
        .interact_text()?;
    Ok(exec_command)
}

async fn collect_containers() -> Result<Vec<DockerContainer>, Box<dyn std::error::Error>> {
    let client = DockerEngineClient::new().await;
    let containers = ContainerAPI::get_all(&client).await?;
    Ok(containers)
}

fn run_docker_exec(
    container: &DockerContainer,
    command: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let status = std::process::Command::new("docker")
        .arg("exec")
        .arg("-it")
        .arg(&container.id)
        .arg("sh")
        .arg("-c")
        .arg(command)
        .status()?;

    if !status.success() {
        eprintln!("Command exited with status: {}", status);
    }
    Ok(())
}

fn run_docker_attach(container: &DockerContainer) -> Result<(), Box<dyn std::error::Error>> {
    eprintln!("Hint: Use Ctrl+P, Ctrl+Q to detach");
    let status = std::process::Command::new("docker")
        .arg("attach")
        .arg(&container.id)
        .status()?;

    if !status.success() {
        eprintln!("Attach exited with status: {}", status);
    }
    Ok(())
}

fn run_docker_compose_attach(container: &DockerContainer) -> Result<(), Box<dyn std::error::Error>> {
    let compose_info = container.compose_info();

    let project = compose_info
        .project
        .ok_or("Not a compose container: project not found")?;
    let service = compose_info
        .service
        .ok_or("Not a compose container: service not found")?;

    eprintln!("Hint: Use Ctrl+P, Ctrl+Q to detach");
    let status = std::process::Command::new("docker")
        .arg("compose")
        .arg("-p")
        .arg(&project)
        .arg("attach")
        .arg(&service)
        .status()?;

    if !status.success() {
        eprintln!("Compose attach exited with status: {}", status);
    }
    Ok(())
}
