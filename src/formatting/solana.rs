use std::borrow::Cow;

use crate::{Chain, error::AddrResult, formatting::Formator, types::address::Address};

pub(crate) struct SolanaFormator;

impl Formator for SolanaFormator {
    const CHAIN: Chain = Chain::Solana;

    fn format<'a>(
        address: &str,
    ) -> AddrResult<'a, Address> {
        let normalized = address.trim().to_lowercase();

        Ok(Address::new(
            Self::CHAIN,
            Cow::Owned(normalized),
        ))
    }
}
