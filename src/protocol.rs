use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::time::Duration;

pub const PROTOCOL_VERSION: u32 = 1;
pub const DEFAULT_TIMEOUT_MS: u64 = 30_000;
pub const MAX_TIMEOUT_MS: u64 = 24 * 60 * 60 * 1000;

#[derive(Debug, Deserialize, Serialize)]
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
        if self.protocol != PROTOCOL_VERSION {
            return Err(format!(
                "unsupported protocol version: {}",
                self.protocol
            ));
        }
        if self.request_id.is_empty()
            || self.request_id.len() > 128
            || !self.request_id.chars().all(|character| {
                character.is_ascii_alphanumeric()
                    || matches!(character, '.' | '_' | '-')
            })
            || self.request_id == "."
            || self.request_id == ".."
        {
            return Err(
                "request_id must contain 1..=128 safe ASCII characters".to_owned()
            );
        }
        let executable = PathBuf::from(&self.executable);
        if !executable.is_absolute()
            || self.executable.contains('\0')
            || self.executable.contains('\n')
        {
            return Err("executable must be an absolute single-line path".to_owned());
        }
        if self.args.iter().any(|argument| argument.contains('\0')) {
            return Err("arguments must not contain NUL bytes".to_owned());
        }
        if let Some(cwd) = &self.cwd {
            if cwd.as_os_str().to_string_lossy().contains('\0') {
                return Err("cwd contains a NUL byte".to_owned());
            }
        }
        for (key, value) in &self.env {
            let mut characters = key.chars();
            let valid_name = characters
                .next()
                .is_some_and(|first| first.is_ascii_alphabetic() || first == '_')
                && characters.all(|character| {
                    character.is_ascii_alphanumeric() || character == '_'
                });
            let reserved = key == "PATH"
                || key == "IFS"
                || key == "ENV"
                || key == "BASH_ENV"
                || key.starts_with("LD_");
            if !valid_name || reserved || value.contains('\0') {
                return Err(format!("invalid or reserved environment entry: {key:?}"));
            }
        }
        let timeout = self.timeout_ms.unwrap_or(DEFAULT_TIMEOUT_MS);
        if timeout == 0 || timeout > MAX_TIMEOUT_MS {
            return Err(format!(
                "timeout_ms must be between 1 and {MAX_TIMEOUT_MS}"
            ));
        }
        Ok(())
    }

    pub fn timeout(&self) -> Duration {
        Duration::from_millis(self.timeout_ms.unwrap_or(DEFAULT_TIMEOUT_MS))
    }

    pub fn environment_keys(&self) -> Vec<String> {
        self.env.keys().cloned().collect()
    }
}

#[derive(Debug, Serialize)]
pub struct Event<'a> {
    pub protocol: u32,
    #[serde(rename = "type")]
    pub kind: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}
