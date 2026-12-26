use crate::config::Config;
use super::next;

pub(super) fn apply(
    config: &mut Config,
    option: &str,
    args: &mut impl Iterator<Item = String>,
) -> Result<(), String> {
    let value = next(args, option)?;
    match option {
        "--port-name" => config.port_name = value,
        "--sysfs-root" => config.sysfs_root = value.into(),
        "--dev-root" => config.dev_root = value.into(),
        "--audit-log" => config.audit_log = value.into(),
        "--runs-dir" => config.runs_dir = value.into(),
        _ => unreachable!(),
    }
    Ok(())
}
