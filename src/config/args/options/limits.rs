use crate::config::Config;
use super::next;

pub(super) fn apply(
    config: &mut Config,
    option: &str,
    args: &mut impl Iterator<Item = String>,
) -> Result<(), String> {
    let value = next(args, option)?;
    match option {
        "--scan-interval-ms" => {
            let number = parse_number::<u64>(&value, option)?;
            if number == 0 || number > 60_000 {
                return Err("scan interval must be 1..=60000".into());
            }
            config.scan_interval =
                std::time::Duration::from_millis(number);
        }
        "--max-frame-bytes" => {
            let number = parse_number::<usize>(&value, option)?;
            if !(1024..=16 * 1024 * 1024).contains(&number) {
                return Err("frame size must be 1024..=16777216".into());
            }
            config.max_frame_bytes = number;
        }
        _ => unreachable!(),
    }
    Ok(())
}

fn parse_number<T: std::str::FromStr>(
    value: &str, option: &str,
) -> Result<T, String> {
    value.parse().map_err(|_| format!("invalid {option}"))
}
