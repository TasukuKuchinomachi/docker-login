use crate::docker::container::Container;

pub struct ContainerAPI {}

impl ContainerAPI {
    pub async fn get_all(
        client: &crate::docker::docker_engine::Client,
    ) -> Result<Vec<Container>, Box<dyn std::error::Error>> {
        let path  = "http://docker-engine-api/containers/json";
        let client= &client.request_client;
        let response = client.get(path).send().await?;
        let containers: Vec<Container> = response.json().await?;
        Ok(containers)
    }
}
