use serde::Deserialize;

const EMBEDDED_CONFIG: &str = include_str!("../config.json");

#[derive(Debug, Deserialize)]
pub struct AppConfig {
    pub app_dir_name: String,
    pub folders: Vec<FolderSpec>,
}

#[derive(Debug, Deserialize)]
pub struct FolderSpec {
    pub path: String,
    pub display_name: Option<String>,
    pub icon: String,
}

impl AppConfig {
    pub fn load() -> Result<Self, String> {
        serde_json::from_str(EMBEDDED_CONFIG)
            .map_err(|e| format!("Failed to parse embedded config.json: {e}"))
    }
}
