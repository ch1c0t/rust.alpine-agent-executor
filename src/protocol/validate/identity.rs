use crate::protocol::{Request, PROTOCOL_VERSION};

pub(super) fn check(request: &Request) -> Result<(), String> {
    if request.protocol != PROTOCOL_VERSION {
        return Err(format!(
            "unsupported protocol version: {}", request.protocol,
        ));
    }
    let id = &request.request_id;
    let safe = id.chars().all(|character| {
        character.is_ascii_alphanumeric()
            || matches!(character, '.' | '_' | '-')
    });
    if id.is_empty() || id.len() > 128 || !safe
        || id == "." || id == ".."
    {
        return Err("request_id must be 1..=128 safe ASCII chars".into());
    }
    Ok(())
}
