mod docker;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = docker::docker_engine::Client::new().await;
    let containers: Vec<docker::container::Container> =
        docker::docker_engine::api::ContainerAPI::get_all(&client).await?;
    run_docker_exec(&containers[0], "bash")?;
    Ok(())
}

fn run_docker_exec(
    container: &docker::container::Container,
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
