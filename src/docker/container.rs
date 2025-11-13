use std::{collections::HashMap, fmt::Display};

use serde::{Deserialize, Serialize};
#[derive(Serialize, Deserialize)]
pub struct Container {
    #[serde(alias = "Id")]
    pub id: String,

    #[serde(alias = "Names")]
    pub names: Vec<String>,

    #[serde(alias = "Status")]
    pub status: String,

    #[serde(alias = "Labels")]
    pub labels: HashMap<String, String>,
}

impl Container {
    pub fn compose_info(&self) -> ComposeInfo {
        ComposeInfo {
            project: self.labels.get("com.docker.compose.project").cloned(),
        }
    }
}

fn combine_names(names: &Vec<String>) -> String {
    let prefix_removed_names: Vec<&str> = names
        .iter()
        .map(|name| name.strip_prefix("/").unwrap_or(name))
        .collect();
    prefix_removed_names.join(",")
}

impl Display for Container {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{} {}",
            self.compose_info().project.unwrap_or("".to_string()),
            combine_names(&self.names),
        )
    }
}

pub struct ComposeInfo {
    pub project: Option<String>,
    // NOTE: label の com.docker.compose.* で取得できるものを列挙していく予定
    // pub service: Option<String>,
    // pub container_number: Option<String>,
    // pub config_hash: Option<String>,
    // pub version: Option<String>,
}
