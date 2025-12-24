
use std::borrow::Cow;

use crate::{AddrError, Chain, error::AddrResult, types::address::Address, validation::Validator};
pub(crate) struct EthereumValidator;

impl Validator for EthereumValidator {
    const CHAIN: Chain = Chain::Ethereum;

    fn validate<'a>(address: Cow<'a, str>) -> AddrResult<'a, Address> {
        if !address.starts_with("0x") {
            return Err(
                AddrError::InvalidAddress("Ethereum must start with 0x".into())
            );
        }

        if address.len() != 42 {
            return Err(AddrError::InvalidLength(Self::CHAIN.name().into()));
        }

        let hex_part = &address[2..];

        if !hex_part.chars().all(|c| c.is_ascii_hexdigit()) {
            return Err(
                AddrError::InvalidAddress("Ethereum contains non-hex characters".into())
            );
        }

        #[cfg(feature = "evm-checksum")]
        {
            use crate::utils::checksum::to_checksum_address;

            let checksummed = to_checksum_address(hex_part);

            if checksummed != hex_part {
                return Err(AddrError::invalid_checksum("EIP-55 mismatch"))
            }
            
        }

        Ok(Address::new(Self::CHAIN, address))
    }
}
