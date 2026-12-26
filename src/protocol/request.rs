use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::time::Duration;

use super::validate;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    pub protocol: u32,
    pub request_id: String,
    pub executable: String,
    #[serde(default)]
    pub args: Vec<String>,
    #[serde(default)]
    pub env: BTreeMap<String, String>,
    pub cwd: Option<PathBuf>,
    pub timeout_ms: Option<u64>,
}

impl Request {
    pub fn validate(&self) -> Result<(), String> {
        validate::check(self)
    }

    pub fn timeout(&self) -> Duration {
        Duration::from_millis(
            self.timeout_ms.unwrap_or(super::DEFAULT_TIMEOUT_MS),
        )
    }

    pub fn environment_keys(&self) -> Vec<String> {
        self.env.keys().cloned().collect()
    }
}
