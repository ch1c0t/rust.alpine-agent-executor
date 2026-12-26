use crate::protocol::Request;
use std::io;
use std::path::Path;

use super::{directory, files, manifest, RunArtifacts};

impl RunArtifacts {
    pub fn create(
        root: &Path, request: &Request, started: u128,
    ) -> io::Result<Self> {
        let directory = directory::create(root, &request.request_id)?;
        let stdout_path = directory.join("stdout.bin");
        let stderr_path = directory.join("stderr.bin");
        let manifest_path = directory.join("request.json");
        let manifest_sha =
            manifest::write(&manifest_path, request, started)?;
        let stdout = files::create_output(&stdout_path)?;
        let stderr = files::create_output(&stderr_path)?;
        Ok(Self { directory, stdout_path, stderr_path,
            stdout, stderr, manifest_sha })
    }
}
