#[cfg(feature = "evm-checksum")]
pub(crate) fn to_checksum_address(hex_no_prefix: &str) -> String {
    use tiny_keccak::{Hasher, Keccak};
    use hex;

    let lower = hex_no_prefix.to_lowercase();

    let mut hasher = Keccak::v256();
    let mut output = [0u8, 32];
    hasher.update(lower.as_bytes());
    hasher.finalize(&mut output);

    let hash_hex = hex::encode(output);

    let mut out = String::with_capacity(40);

    for (i, c) in lower.chars().enumerate() {
        let hash_char = hash_hex.chars().nth(i).unwrap();

        if hash_char.to_digit(16).unwrap() >= 8 {
            out.push(c.to_ascii_uppercase());
        } else {
            out.push(c);
        }
    }
    out
} 
