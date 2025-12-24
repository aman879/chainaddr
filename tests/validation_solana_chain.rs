use chainaddr::{AddrError, Chain, types::address::Address, validate_wallet_address};

#[test]
fn test_solana_valid_address() {
    let valid = [
        "Hq2wp8uJ9jCPsYgNHex8RtqdvMPfVGoYwjvF1ATiwn2Y",
        "NA247a7YE9S3p9CdKmMyETx8TTwbSdVbVYHHxpnHTUV",
    ];
    for addr in valid {
        let res = validate_wallet_address(Chain::Solana, addr);
        assert!(res.is_ok());
        let a:Address = res.unwrap();
        assert_eq!(a.as_str(), addr);
        assert_eq!(a.chain, Chain::Solana);
    }
}

#[test]
fn test_solana_invalid_length() {
    let short = "NA247a7YE9S3p9CdKmyETx8TTwbSdVY";
    let long = "A".repeat(50);

    assert!(matches!(validate_wallet_address(Chain::Solana, short), Err(AddrError::InvalidLength(_))));
    assert!(matches!(validate_wallet_address(Chain::Solana, long), Err(AddrError::InvalidLength(_))));
}

#[test]
fn test_solana_invalid_chars() {
    let invalid = "9xCwzGqE5X2fB8H1J4kT3R6Y8L1M0N5V7wQ2E4F6G7H8";

    assert!(matches!(validate_wallet_address(Chain::Solana, invalid), Err(AddrError::InvalidAddress(_))));
}


#[test]
fn test_solana_invalid_decoded_len() {
    let maybe = "11111111111111111111111111111111"; 
    assert!(matches!(validate_wallet_address(Chain::Solana, maybe), Err(AddrError::InvalidLength(_))));
}