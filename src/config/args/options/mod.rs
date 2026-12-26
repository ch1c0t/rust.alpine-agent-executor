mod limits;
mod paths;

use crate::config::Config;

fn next(
    args: &mut impl Iterator<Item = String>,
    option: &str,
) -> Result<String, String> {
    args.next().ok_or_else(|| format!("missing value for {option}"))
}

pub(super) fn apply(
    config: &mut Config,
    option: &str,
    args: &mut impl Iterator<Item = String>,
) -> Result<(), String> {
    match option {
        "--port-name" | "--sysfs-root" | "--dev-root"
        | "--audit-log" | "--runs-dir" => {
            paths::apply(config, option, args)
        }
        "--scan-interval-ms" | "--max-frame-bytes" => {
            limits::apply(config, option, args)
        }
        _ => Err(format!("unknown argument: {option}")),
    }
}
