use crate::protocol::Request;

pub(super) fn check(request: &Request) -> Result<(), String> {
    for (key, value) in &request.env {
        let mut chars = key.chars();
        let first = chars.next();
        let valid = first.map_or(false, |c| {
            c.is_ascii_alphabetic() || c == '_'
        }) && chars.all(|c| c.is_ascii_alphanumeric() || c == '_');
        if !valid || reserved(key) || value.contains('\0') {
            return Err(format!("invalid environment key: {key:?}"));
        }
    }
    Ok(())
}

fn reserved(key: &str) -> bool {
    matches!(key, "PATH" | "IFS" | "ENV" | "BASH_ENV")
        || key.starts_with("LD_")
}
