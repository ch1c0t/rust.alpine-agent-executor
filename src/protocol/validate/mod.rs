mod environment;
mod executable;
mod identity;
mod timeout;

use super::Request;

pub(super) fn check(request: &Request) -> Result<(), String> {
    identity::check(request)?;
    executable::check(request)?;
    environment::check(request)?;
    timeout::check(request)
}
