#[cfg(feature = "evm-checksum")]
pub (crate) struct EhtereumFormator;

#[cfg(feature = "evm-checksum")]
use crate::{Chain, error::AddrResult, formatting::Formator, types::address::Address, utils::checksum::to_checksum_address};


#[cfg(feature = "evm-checksum")]
impl Formator for EhtereumFormator {
    const CHAIN: Chain = Chain::Ethereum;

    fn format<'a>(address: &str) -> AddrResult<'a, Address> {
        let hex = address.strip_prefix("0x").unwrap_or(&address);
        let checksummed =  to_checksum_address(hex);
        Ok(Address::new(Self::CHAIN, format!("0x{}", checksummed)))
    }
}