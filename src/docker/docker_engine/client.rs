use std::path::PathBuf;

pub struct Client {
    pub request_client: reqwest::Client,
}

impl Client {
    pub async fn new() -> Self {
        let path = PathBuf::from("/var/run/docker.sock");
        let client = reqwest::Client::builder()
            .unix_socket(path)
            .build()
            .unwrap();
        Client {
            request_client: client,
        }
    }
}
