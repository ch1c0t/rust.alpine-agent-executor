use crate::config::Config;
use crate::device::{DiscoveredPort, Port};
use std::thread;

pub(super) fn port(
    found: &DiscoveredPort, config: &Config,
) -> Option<Port> {
    match Port::open(&found.device_path) {
        Ok(port) => Some(port),
        Err(error) => {
            let path = found.device_path.display();
            eprintln!("cannot open {path}: {error}");
            thread::sleep(config.scan_interval);
            None
        }
    }
}
