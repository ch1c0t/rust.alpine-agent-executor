use crate::protocol::{Request, DEFAULT_TIMEOUT_MS, MAX_TIMEOUT_MS};

pub(super) fn check(request: &Request) -> Result<(), String> {
    let timeout = request.timeout_ms.unwrap_or(DEFAULT_TIMEOUT_MS);
    if timeout == 0 || timeout > MAX_TIMEOUT_MS {
        return Err(format!("timeout must be 1..={MAX_TIMEOUT_MS} ms"));
    }
    Ok(())
}
