use serde::{Deserialize, Serialize};
#[derive(Serialize, Deserialize)]
pub struct Container {
    #[serde(alias = "Id")]
    pub id: String,

    #[serde(alias = "Names")]
    pub names: Vec<String>,

    #[serde(alias = "Status")]
    pub status: String,
}
