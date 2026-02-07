use crate::cli::Action;
use crate::docker::{Client, Container};
use crate::ui;

pub async fn run_interactive_mode() -> Result<(), Box<dyn std::error::Error>> {
    let containers = collect_containers().await?;
    let selected_container = ui::select_container(&containers)?;
    let action = ui::select_action()?;

    match action {
        Action::Exec => {
            let exec_command = ui::input_exec_command()?;
            run_docker_exec(&containers[selected_container], &exec_command)?;
        }
        Action::Attach => {
            let container = &containers[selected_container];
            let compose_info = container.compose_info();
            if compose_info.is_compose_container() {
                let use_compose = ui::select_attach_mode()?;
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

pub async fn run_exec_mode() -> Result<(), Box<dyn std::error::Error>> {
    let containers = collect_containers().await?;
    let selected_container = ui::select_container(&containers)?;
    let exec_command = ui::input_exec_command()?;
    run_docker_exec(&containers[selected_container], &exec_command)?;
    Ok(())
}

pub async fn run_attach_mode(use_compose: bool) -> Result<(), Box<dyn std::error::Error>> {
    let containers = collect_containers().await?;
    let selected_container = ui::select_container(&containers)?;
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

async fn collect_containers() -> Result<Vec<Container>, Box<dyn std::error::Error>> {
    let client = Client::new()?;
    let containers = client.get_containers().await?;
    Ok(containers)
}

fn run_docker_command(args: &[&str], hint: Option<&str>) -> Result<(), Box<dyn std::error::Error>> {
    if let Some(hint) = hint {
        eprintln!("Hint: {hint}");
    }
    let status = std::process::Command::new("docker")
        .args(args)
        .status()?;
    if !status.success() {
        eprintln!("Command exited with status: {status}");
    }
    Ok(())
}

fn run_docker_exec(
    container: &Container,
    command: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    run_docker_command(&["exec", "-it", &container.id, "sh", "-c", command], None)
}

fn run_docker_attach(container: &Container) -> Result<(), Box<dyn std::error::Error>> {
    run_docker_command(
        &["attach", &container.id],
        Some("Use Ctrl+P, Ctrl+Q to detach"),
    )
}

fn run_docker_compose_attach(container: &Container) -> Result<(), Box<dyn std::error::Error>> {
    let compose_info = container.compose_info();
    let project = compose_info
        .project
        .ok_or("Not a compose container: project not found")?;
    let service = compose_info
        .service
        .ok_or("Not a compose container: service not found")?;
    run_docker_command(
        &["compose", "-p", &project, "attach", &service],
        Some("Use Ctrl+P, Ctrl+Q to detach"),
    )
}
