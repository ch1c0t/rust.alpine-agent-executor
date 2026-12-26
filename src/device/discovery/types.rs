use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct DiscoveredPort {
    pub class_entry: String,
    pub device_path: PathBuf,
}
