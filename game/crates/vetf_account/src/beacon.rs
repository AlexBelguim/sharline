//! The beacon (ACCOUNTS.md section 4.3): the account's newest sign-in record on the n0 pkarr relay, the discovery
//! service the game already uses so friends can dial it.
//!
//! It is published under a **beacon key** derived from the account secret ([`beacon_key`]), so only holders of the
//! account key can find or write it: friends and strangers can't watch a player switch PCs, and the account's own
//! Iroh endpoint (which publishes its addresses under the account key) is never overwritten. The packet holds one
//! TXT record, `_shardline` = `s1.` + base64url of the record's bytes (device, seq, issued, signature).
//!
//! The running game reads the beacon now and then and writes it at each sign-in. A pkarr relay keeps the packet
//! with the newest *timestamp*, which comes from the writer's clock; [`packet`] puts the timestamp above the stored
//! one, so a PC whose clock runs behind can still replace the record.

use crate::signin::SignIn;
use anyhow::{Result, anyhow};
use iroh::address_lookup::{N0_DNS_PKARR_RELAY_PROD, PkarrRelayClient};
use iroh::{Endpoint, SecretKey};
use iroh_dns::pkarr::{SignedPacket, Timestamp};
use std::sync::{Arc, Mutex};

pub const TXT_NAME: &str = "_shardline";
const PREFIX: &str = "s1.";
/// How long resolvers may cache the beacon (seconds).
pub const TTL: u32 = 60;

/// The key the beacon is published under: derived from the account secret, so only account holders know it.
pub fn beacon_key(account: &SecretKey) -> SecretKey {
    SecretKey::from_bytes(&blake3::derive_key("shardline account beacon v1", &account.to_bytes()))
}

/// The TXT value for a record.
pub fn encode_txt(rec: &SignIn) -> String {
    format!("{PREFIX}{}", data_encoding::BASE64URL_NOPAD.encode(&rec.to_bytes()))
}

/// The record in a TXT value, if it is one of `account`'s and its signature checks.
pub fn decode_txt(account: [u8; 32], txt: &str) -> Option<SignIn> {
    let bytes = data_encoding::BASE64URL_NOPAD.decode(txt.strip_prefix(PREFIX)?.as_bytes()).ok()?;
    SignIn::from_bytes(account, &bytes).filter(SignIn::verify)
}

/// The signed packet for `rec`, its timestamp above `after_us` (the stored packet's) when given.
pub fn packet(beacon: &SecretKey, rec: &SignIn, after_us: Option<u64>) -> Result<SignedPacket> {
    let p = SignedPacket::from_txt_strings(beacon, TXT_NAME, [encode_txt(rec)], TTL).map_err(|e| anyhow!("{e}"))?;
    match after_us {
        Some(after) if p.timestamp().as_micros() <= after => {
            // Signed again with a later timestamp (BEP 44's signable form, as pkarr signs it).
            let ts = after + 1;
            let encoded = p.encoded_packet();
            let mut signable = format!("3:seqi{ts}e1:v{}:", encoded.len()).into_bytes();
            signable.extend_from_slice(encoded);
            let sig = beacon.sign(&signable);
            SignedPacket::from_parts_unchecked(
                beacon.public().as_bytes(),
                &sig.to_bytes(),
                Timestamp::from_micros(ts),
                encoded,
            )
            .map_err(|e| anyhow!("{e}"))
        }
        _ => Ok(p),
    }
}

/// The newest valid record of `account` in a packet.
pub fn read_packet(account: [u8; 32], p: &SignedPacket) -> Option<SignIn> {
    p.txt_records(TXT_NAME).iter().filter_map(|t| decode_txt(account, t)).max_by_key(|r| r.order())
}

/// A stand-in pkarr relay in memory (tests), shared by every [`Beacon::memory`] of one account.
pub type MemoryRelay = Arc<Mutex<Option<SignedPacket>>>;

/// Where the beacon lives.
#[derive(Clone)]
pub enum Beacon {
    /// The n0 pkarr relay.
    Pkarr { client: PkarrRelayClient, key: SecretKey, account: [u8; 32] },
    /// A stand-in relay in memory (tests): it keeps the packet with the newest timestamp, like a pkarr relay.
    Memory { cell: MemoryRelay, key: SecretKey, account: [u8; 32] },
    /// No beacon (local-only runs): records travel through friends only.
    Off,
}

impl Beacon {
    /// The beacon of `account` on the n0 relay, over `endpoint`'s TLS and DNS setup (any internet endpoint).
    pub fn pkarr(endpoint: &Endpoint, account: &SecretKey) -> Result<Beacon> {
        let url = N0_DNS_PKARR_RELAY_PROD.parse::<url::Url>()?;
        let dns = endpoint.dns_resolver()?.clone();
        let client = PkarrRelayClient::new(url, endpoint.tls_config().clone(), dns);
        Ok(Beacon::Pkarr { client, key: beacon_key(account), account: *account.public().as_bytes() })
    }

    pub fn memory(cell: MemoryRelay, account: &SecretKey) -> Beacon {
        Beacon::Memory { cell, key: beacon_key(account), account: *account.public().as_bytes() }
    }

    async fn stored(&self) -> Result<Option<SignedPacket>> {
        match self {
            Beacon::Pkarr { client, key, .. } => Ok(client.resolve(key.public()).await.ok()),
            Beacon::Memory { cell, .. } => Ok(cell.lock().map_err(|_| anyhow!("poisoned"))?.clone()),
            Beacon::Off => Ok(None),
        }
    }

    /// The newest record on the beacon (None: never written, or unreachable).
    pub async fn read(&self) -> Result<Option<SignIn>> {
        let account = match self {
            Beacon::Pkarr { account, .. } | Beacon::Memory { account, .. } => *account,
            Beacon::Off => return Ok(None),
        };
        Ok(self.stored().await?.and_then(|p| read_packet(account, &p)))
    }

    /// Put `rec` on the beacon (replacing what is there: callers check [`Self::read`] first).
    pub async fn write(&self, rec: &SignIn) -> Result<()> {
        let stored = self.stored().await?.map(|p| p.timestamp().as_micros());
        match self {
            Beacon::Pkarr { client, key, .. } => {
                let p = packet(key, rec, stored)?;
                client.publish(&p).await.map_err(|e| anyhow!("publishing the beacon: {e}"))
            }
            Beacon::Memory { cell, key, .. } => {
                let p = packet(key, rec, stored)?;
                let mut cell = cell.lock().map_err(|_| anyhow!("poisoned"))?;
                if cell.as_ref().is_some_and(|old| !p.more_recent_than(old)) {
                    return Err(anyhow!("the relay keeps a newer packet"));
                }
                *cell = Some(p);
                Ok(())
            }
            Beacon::Off => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keys::DeviceId;

    #[test]
    fn records_travel_in_a_signed_packet_only_account_holders_can_write() {
        let account = SecretKey::from_bytes(&[3; 32]);
        let a = *account.public().as_bytes();
        let beacon = beacon_key(&account);
        assert_ne!(beacon.public(), account.public(), "never the account's own endpoint record");
        assert_eq!(beacon_key(&account).public(), beacon.public(), "every holder derives the same key");
        let rec = SignIn::new(&account, DeviceId([1; 16]), 77, 1234);
        let txt = encode_txt(&rec);
        assert!(txt.len() < 245, "fits a TXT string: {}", txt.len());
        assert_eq!(decode_txt(a, &txt), Some(rec));
        assert_eq!(decode_txt(*SecretKey::from_bytes(&[4; 32]).public().as_bytes(), &txt), None, "another account");
        assert_eq!(decode_txt(a, "s1.AAAA"), None);

        let p = packet(&beacon, &rec, None).unwrap();
        let checked = SignedPacket::from_bytes(p.as_bytes()).expect("pkarr's own check passes");
        assert_eq!(read_packet(a, &checked), Some(rec));

        // A stored packet from a PC whose clock runs ahead: the new packet goes above it, still validly signed.
        let ahead = p.timestamp().as_micros() + 3_600_000_000;
        let later = packet(&beacon, &rec, Some(ahead)).unwrap();
        assert_eq!(later.timestamp().as_micros(), ahead + 1);
        let checked = SignedPacket::from_bytes(later.as_bytes()).expect("re-signed packet verifies");
        assert!(checked.more_recent_than(&p));
        assert_eq!(read_packet(a, &checked), Some(rec));
    }

    #[tokio::test]
    async fn the_memory_beacon_behaves_like_a_relay() {
        let account = SecretKey::from_bytes(&[5; 32]);
        let cell = Arc::new(Mutex::new(None));
        let b = Beacon::memory(cell.clone(), &account);
        assert_eq!(b.read().await.unwrap(), None, "never written");
        let r1 = SignIn::new(&account, DeviceId([1; 16]), 10, 10);
        let r2 = SignIn::new(&account, DeviceId([2; 16]), 11, 11);
        b.write(&r1).await.unwrap();
        assert_eq!(b.read().await.unwrap(), Some(r1));
        b.write(&r2).await.unwrap();
        assert_eq!(b.read().await.unwrap(), Some(r2));
        assert_eq!(Beacon::Off.read().await.unwrap(), None);
    }
}
