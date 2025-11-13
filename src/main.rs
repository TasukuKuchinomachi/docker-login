use dialoguer::{Input, Select, theme::ColorfulTheme};

mod docker;
use docker::container::Container as DockerContainer;
use docker::docker_engine::Client as DockerEngineClient;
use docker::docker_engine::api::ContainerAPI;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let containers: Vec<DockerContainer> = collect_containers().await?;
    let selection = Select::with_theme(&ColorfulTheme::default())
        .with_prompt("Select a container to exec into")
        .items(&containers)
        .default(0)
        .interact()?;
    let exec_command: String = Input::new()
        .with_prompt("exec command?")
        .default(String::from("ash"))
        .interact_text()
        .unwrap();
    run_docker_exec(&containers[selection], &exec_command)?;
    Ok(())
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
