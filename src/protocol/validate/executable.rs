use crate::protocol::Request;
use std::path::PathBuf;

pub(super) fn check(request: &Request) -> Result<(), String> {
    let executable = PathBuf::from(&request.executable);
    let invalid = !executable.is_absolute()
        || request.executable.contains('\0')
        || request.executable.contains('\n');
    if invalid {
        return Err("executable must be an absolute path".into());
    }
    if request.args.iter().any(|arg| arg.contains('\0')) {
        return Err("arguments must not contain NUL bytes".into());
    }
    Ok(())
}
