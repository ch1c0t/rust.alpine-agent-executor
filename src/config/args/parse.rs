use crate::config::Config;

use super::{help, options, validate};

pub fn parse_args<I>(args: I) -> Result<Option<Config>, String>
where
    I: IntoIterator<Item = String>,
{
    let mut config = Config::default();
    let mut args = args.into_iter();
    while let Some(option) = args.next() {
        match option.as_str() {
            "-h" | "--help" => {
                help::print();
                return Ok(None);
            }
            "--version" => {
                println!("{}", env!("CARGO_PKG_VERSION"));
                return Ok(None);
            }
            _ => options::apply(&mut config, &option, &mut args)?,
        }
    }
    validate::check(&config)?;
    Ok(Some(config))
}
