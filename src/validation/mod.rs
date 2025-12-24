use std::borrow::Cow;

use crate::{Chain, error::AddrResult, types::address::Address, validation::{ ethereum::EthereumValidator, solana::SolanaValidator}};

mod solana;
mod ethereum;
pub trait Validator {
    const CHAIN: Chain;
    fn validate<'a>(address: Cow<'a, str>) -> AddrResult<'a, Address>;
}

pub fn validate_wallet_address<'a, S>(
    chain: Chain,
    address: S
) -> AddrResult<'a, Address>
where
    S: Into<Cow<'a, str>>
{
    let cow = address.into();
    match chain {
        Chain::Solana => SolanaValidator::validate(cow),
        Chain::Ethereum => EthereumValidator::validate(cow)
    }
}