mod entry;
mod scan;
mod types;

pub use scan::discover_port;
pub use types::DiscoveredPort;

#[cfg(test)]
mod tests;
