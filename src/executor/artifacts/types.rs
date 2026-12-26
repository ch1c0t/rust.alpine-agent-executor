use std::fs::File;
use std::path::PathBuf;

pub struct RunArtifacts {
    pub directory: PathBuf,
    pub stdout_path: PathBuf,
    pub stderr_path: PathBuf,
    pub stdout: File,
    pub stderr: File,
    pub manifest_sha: String,
}
