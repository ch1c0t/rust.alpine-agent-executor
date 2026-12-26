use crate::config::Config;

pub(super) fn check(config: &Config) -> Result<(), String> {
    let name = &config.port_name;
    if name.trim().is_empty()
        || name.contains('\n')
        || name.contains('\0')
    {
        return Err("port name must be a non-empty single line".into());
    }
    Ok(())
}
