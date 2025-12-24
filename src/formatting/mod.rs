use crate::{Chain, error::AddrResult, formatting::solana::SolanaFormator, types::address::Address};

pub mod solana;
pub mod ethereum;

pub trait Formator {
    const CHAIN: Chain;
    fn format<'a>(address: &str) -> AddrResult<'a, Address>;
}

pub fn format_wallet_address<'a, S>(
    chain: Chain,
    address: S
) -> AddrResult<'a, Address>
where 
    S: AsRef<str>
{
    let s = address.as_ref();
    match chain {
        Chain::Solana => SolanaFormator::format(s),
        Chain::Ethereum => format_ethereum(s)
    }
}

#[cfg(feature = "evm-checksum")]
fn format_ethereum<'a>(s: &str) -> AddrResult<'a, Address> {
    use crate::formatting::ethereum::EhtereumFormator;
    EhtereumFormator::format(s)
}

#[cfg(not(feature = "evm-checksum"))]
fn format_ethereum<'a>(_s: &str) -> AddrResult<'a, Address> {
    use crate::AddrError;

    Err(AddrError::FeatureNotEnabled {
        required_feature: "evm-checksum".into(),
    })
}
