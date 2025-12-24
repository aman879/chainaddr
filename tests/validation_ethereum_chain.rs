use chainaddr::{AddrError, Chain, types::address::Address, validate_wallet_address};

#[test]
fn test_ethereum_valid_address() {
    let valid = vec![
        "0x52908400098527886E0F7030069857D2E4169EE7",
        "0x8617E340B3D01FA5F11F306F4090FD50E238070D",
    ];

    for addr in valid {
        let res = validate_wallet_address(Chain::Ethereum, addr);
        assert!(res.is_ok());
        let a: Address = res.unwrap();
        assert_eq!(a.chain, Chain::Ethereum);
        assert_eq!(a.as_str(), addr);
        assert_eq!(a.as_str().len(), 42);
    }
}

#[test]
fn test_ethereum_invalid_prefix() {
    let invalid = "1x52908400098527886E0F7030069857D2E4169EE7";
    assert!(matches!(validate_wallet_address(Chain::Ethereum, invalid), Err(AddrError::InvalidAddress(_))));
}

#[test]
fn test_ethereum_invalid_length() {
    let short = "0x1234";
    let long = format!("0x{}", "A".repeat(50));
    assert!(matches!(validate_wallet_address(Chain::Ethereum, short), Err(AddrError::InvalidLength(_))));
    assert!(matches!(validate_wallet_address(Chain::Ethereum, long), Err(AddrError::InvalidLength(_))));
}

#[test]
fn test_ethereum_invalid_hex() {
    let invalid = "0xG2348400098527886E0F7030069857D2E4169EE7";
    assert!(matches!(validate_wallet_address(Chain::Ethereum, invalid), Err(AddrError::InvalidAddress(_))));
}

#[cfg(feature = "evm-checksum")]
#[test]
fn test_ethereum_checksum() {
    let lower = "0x52908400098527886e0f7030069857d2e4169ee7";
    let res = validate_wallet_address(Chain::Ethereum, lower);
    assert!(res.is_ok());
    let addr = res.unwrap();
    assert_eq!(addr.as_str(), "0x52908400098527886E0F7030069857D2E4169EE7");
}

#[cfg(feature = "evm-checksum")]
#[test]
fn test_ethereum_bad_checksum() {
    let addr = "0x52908400098527886E0F7030069857D2E4169Ee7"; 
    assert!(matches!(validate_wallet_address(Chain::Ethereum, addr), Err(AddrError::InvalidChecksum(_))));
}