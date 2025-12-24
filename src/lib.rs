pub mod types;
pub mod error;
pub mod validation;
pub mod utils;
pub mod formatting;

pub use error::AddrError;
pub use types::chain::Chain;

#[cfg(feature = "validation")]
pub use validation::validate_wallet_address;

#[cfg(feature = "formatting")]
pub use formatting::format_wallet_address;

#[cfg(all(feature = "validation", feature = "formatting"))]
use crate::{error::AddrResult, types::address::Address};

#[cfg(all(feature = "validation", feature = "formatting"))]
pub fn validate_and_format<'a>(
    chain: Chain,
    address: &'a str
) -> AddrResult<'a, Address> {
    let validated = validate_wallet_address(chain, address)?;

    let formatted = format_wallet_address(chain, validated.as_str())?;

    Ok(formatted)
}