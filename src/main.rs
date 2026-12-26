mod audit;
mod config;
mod device;
mod executor;
mod protocol;

fn main() {
    let config = match config::parse_args(std::env::args().skip(1)) {
        Ok(Some(config)) => config,
        Ok(None) => return,
        Err(error) => {
            eprintln!("alpine-agent-executor: {error}");
            std::process::exit(2);
        }
    };

    if let Err(error) = executor::run(config) {
        eprintln!("alpine-agent-executor: {error}");
        std::process::exit(1);
    }
}
