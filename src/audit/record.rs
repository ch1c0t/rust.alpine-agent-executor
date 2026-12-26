use super::{timestamp_ms, AuditLog};
use serde::Serialize;
use serde_json::json;
use std::io::{self, Write};

impl AuditLog {
    pub fn record<T: Serialize>(
        &mut self, event: &str, details: T,
    ) -> io::Result<()> {
        let record = json!({
            "timestamp_unix_ms": timestamp_ms(),
            "event": event,
            "details": details,
        });
        serde_json::to_writer(&mut self.file, &record)
            .map_err(io::Error::other)?;
        self.file.write_all(b"\n")?;
        self.file.sync_data()
    }
}
