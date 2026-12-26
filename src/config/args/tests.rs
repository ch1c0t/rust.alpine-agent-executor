use super::parse_args;
use std::time::Duration;

#[test]
fn parses_overrides() {
    let config = parse_args([
        "--port-name".to_owned(), "org.test.exec".to_owned(),
        "--scan-interval-ms".to_owned(), "10".to_owned(),
    ]).unwrap().unwrap();
    assert_eq!(config.port_name, "org.test.exec");
    assert_eq!(config.scan_interval, Duration::from_millis(10));
}

#[test]
fn rejects_zero_scan_interval() {
    let result = parse_args([
        "--scan-interval-ms".to_owned(), "0".to_owned(),
    ]);
    assert!(result.is_err());
}
