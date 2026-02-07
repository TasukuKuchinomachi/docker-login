use std::path::PathBuf;

use crate::docker::container::Container;

pub struct Client {
    request_client: reqwest::Client,
}

impl Client {
    pub fn new() -> Result<Self, reqwest::Error> {
        let path = PathBuf::from("/var/run/docker.sock");
        let client = reqwest::Client::builder()
            .unix_socket(path)
            .build()?;
        Ok(Client {
            request_client: client,
        })
    }

    pub async fn get_containers(&self) -> Result<Vec<Container>, Box<dyn std::error::Error>> {
        let path = "http://docker-engine-api/containers/json";
        let response = self.request_client.get(path).send().await?;
        let containers: Vec<Container> = response.json().await?;
        Ok(containers)
    }
}
