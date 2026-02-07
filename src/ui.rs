use dialoguer::{Input, Select, theme::ColorfulTheme};

use crate::cli::Action;
use crate::docker::Container;

pub fn select_container(containers: &[Container]) -> Result<usize, Box<dyn std::error::Error>> {
    let selection = Select::with_theme(&ColorfulTheme::default())
        .with_prompt("Select a container")
        .items(containers)
        .default(0)
        .interact()?;
    Ok(selection)
}

pub fn select_action() -> Result<Action, Box<dyn std::error::Error>> {
    let actions = vec![Action::Exec, Action::Attach];
    let selection = Select::with_theme(&ColorfulTheme::default())
        .with_prompt("Select action")
        .items(&actions)
        .default(0)
        .interact()?;
    Ok(if selection == 0 { Action::Exec } else { Action::Attach })
}

pub fn select_attach_mode() -> Result<bool, Box<dyn std::error::Error>> {
    let options = vec!["docker attach", "docker compose attach"];
    let selection = Select::with_theme(&ColorfulTheme::default())
        .with_prompt("Select attach mode")
        .items(&options)
        .default(0)
        .interact()?;
    Ok(selection == 1)
}

pub fn input_exec_command() -> Result<String, Box<dyn std::error::Error>> {
    let exec_command: String = Input::new()
        .with_prompt("exec command?")
        .default(String::from("ash"))
        .interact_text()?;
    Ok(exec_command)
}
