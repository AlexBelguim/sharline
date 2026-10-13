//! Fixed-size byte arrays as lower-case hex strings in RON and JSON (keys, ids, signatures).

use serde::{Deserialize, Deserializer, Serializer};

pub fn encode(bytes: &[u8]) -> String {
    data_encoding::HEXLOWER.encode(bytes)
}

pub fn decode<const N: usize>(text: &str) -> Option<[u8; N]> {
    let bytes = data_encoding::HEXLOWER_PERMISSIVE.decode(text.trim().as_bytes()).ok()?;
    bytes.try_into().ok()
}

/// `#[serde(with = "crate::hex::array")]` on a `[u8; N]` field.
pub mod array {
    use super::*;

    pub fn serialize<S: Serializer, const N: usize>(bytes: &[u8; N], s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&encode(bytes))
    }

    pub fn deserialize<'de, D: Deserializer<'de>, const N: usize>(d: D) -> Result<[u8; N], D::Error> {
        let text = String::deserialize(d)?;
        decode(&text).ok_or_else(|| serde::de::Error::custom(format!("expected {} hex digits", N * 2)))
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn round_trip_and_wrong_lengths() {
        let b = [0xABu8, 0x01, 0xFF];
        assert_eq!(super::encode(&b), "ab01ff");
        assert_eq!(super::decode::<3>("AB01ff"), Some(b));
        assert_eq!(super::decode::<4>("ab01ff"), None);
        assert_eq!(super::decode::<3>("zz01ff"), None);
    }
}
