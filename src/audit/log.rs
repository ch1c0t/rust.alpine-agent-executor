use std::fs::File;

pub struct AuditLog {
    pub(super) file: File,
}
