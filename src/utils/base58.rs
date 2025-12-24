use crate::{AddrError, error::AddrResult};


/// base58 alphabet
const ALPHABET: &[u8; 58] = b"123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz";

fn aplhabet_index(byte: u8) -> Option<u32> {
    for (i, &b) in ALPHABET.iter().enumerate() {
        if b == byte {
            return Some(i as u32);
        }
    }
    None
}

/// Decode base58 string into bytes
pub fn decode_base58(s: &str) -> AddrResult<'static, Vec<u8>> {
    if s.is_empty() {
        return Err(AddrError::InvalidLength("empty".into()));
    }

    let mut res: Vec<u8> = vec![0];

    for &b in s.as_bytes() {
        let digit = aplhabet_index(b).ok_or_else(|| {
            let ch = (b as char).to_string();
            AddrError::invalid_length(format!("Invalid base58 character: {}", ch))
        })?;

        let mut carry = digit;
        for byte in res.iter_mut().rev() {
            let acc = (*byte as u32) * 58 + carry;
            *byte = (acc & 0xFF)as u8;
            carry = acc >> 8;
        }
        while carry > 0 {
            res.insert(0, (carry & 0xFF) as u8);
            carry >>=8;
        }
    }

    let mut n_leading = 0usize;
    for c in s.chars() {
        if c == '1' {
            n_leading += 1;
        } else {
            break;
        }
    }
    let mut decoded = vec![0u8; n_leading];
    decoded.extend(res);

    Ok(decoded)
    
}

/// Validate base58 String
pub fn validate_base58_chars(s: &str) -> AddrResult<'static, ()> {
    for c in s.chars() {
        let bytes = c as u8;
        if aplhabet_index(bytes).is_none() {
            return Err(AddrError::invalid_address(format!("invalid base58 char '{}'", c)));
        }
    }

    Ok(())
}