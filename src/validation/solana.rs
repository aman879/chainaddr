use std::borrow::Cow;

use crate::{AddrError, Chain, error::AddrResult, types::address::Address, utils::base58::{decode_base58, validate_base58_chars}, validation::Validator};

pub(crate) struct SolanaValidator;

impl Validator for SolanaValidator {
    const CHAIN: Chain = Chain::Solana;

    fn validate<'a>(address: Cow<'a, str>) -> AddrResult<'a, crate::types::address::Address> {
        // address length should be between 32 to 44
        // we are checking for max length 88 because, 88 is typical for signatures; allow up to 120 safely
        // we do not strictly reject 88 here; we decode below to ensure exact byte length
        // but still enforce a reasonable maximum to avoid huge input
        if address.len() < 32 || address.len() > 88 {
            return Err(AddrError::InvalidLength(Self::CHAIN.name().into()))
        }

        // validate charactee
        validate_base58_chars(address.as_ref())?;

        let decoded = decode_base58(&address)?;
        if decoded.len() != 32 {
            return Err(AddrError::invalid_length(format!("expected 32 bytes, got {}", decoded.len())));
        }
        Ok(Address::new(Self::CHAIN, address))
    }    
}