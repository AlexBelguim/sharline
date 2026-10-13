//! Moving the account to another PC with a pairing code (ACCOUNTS.md section 5.1).
//!
//! The old PC shows a [`PairingCode`] (12 Crockford characters: 50 random bits and a 10-bit check, valid for
//! [`CODE_TTL`], one use). Both PCs stretch it with Argon2id into three keys ([`Keys`]):
//!
//! 1. a **rendezvous key**: the old PC listens as that Iroh endpoint on [`ALPN`]; the new PC dials it by its id
//!    (n0 relays and discovery), and QUIC's TLS proves it reached the holder of the code-derived key;
//! 2. a **proof key**: the new PC's first message is a keyed hash of its own endpoint id, so someone who only saw the
//!    rendezvous id (a relay) can't take the account; a wrong proof ends the transfer (one try per code);
//! 3. a **seal key**: the bundle is sealed with XChaCha20-Poly1305 on top of QUIC's TLS.
//!
//! The new PC installs the bundle (it signs in and becomes the active PC) and answers OK; the old PC then marks
//! itself signed out ("moved").

use crate::backup::{self, Bundle, KdfParams};
use crate::keys::DeviceId;
use crate::net::{self, Net};
use anyhow::{Result, anyhow, bail};
use iroh::{EndpointAddr, SecretKey};
use serde::{Deserialize, Serialize};
use std::time::Duration;
use tokio::time::timeout;

pub const ALPN: &[u8] = b"shardline/transfer/1";
/// How long a code stays valid.
pub const CODE_TTL: Duration = Duration::from_secs(600);
const MAX_BUNDLE: usize = 32 * 1024 * 1024;
const SEAL_AAD: &[u8] = b"shardline transfer v1 bundle";
/// Crockford's base 32 (no I, L, O or U).
const ALPHABET: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";
const SECRET_BITS: u32 = 50;

/// A pairing code: 50 random bits, shown with a 10-bit check as `XXXX-XXXX-XXXX`.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct PairingCode(u64);

impl std::fmt::Debug for PairingCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("PairingCode(…)")
    }
}

impl PairingCode {
    pub fn random() -> PairingCode {
        PairingCode(u64::from_le_bytes(crate::random_bytes()) & ((1 << SECRET_BITS) - 1))
    }

    fn check(v: u64) -> u64 {
        let h = blake3::hash(&[b"shardline pairing check".as_slice(), &v.to_le_bytes()].concat());
        u64::from(u16::from_le_bytes([h.as_bytes()[0], h.as_bytes()[1]]) & 0x3FF)
    }

    /// The code as shown and typed: "K7Q2-M9XD-4RPA".
    pub fn text(&self) -> String {
        let all = (self.0 << 10) | Self::check(self.0);
        let chars: Vec<char> = (0..12).rev().map(|i| ALPHABET[((all >> (5 * i)) & 31) as usize] as char).collect();
        chars.chunks(4).map(|c| c.iter().collect::<String>()).collect::<Vec<_>>().join("-")
    }

    /// A code as typed: any case, dashes and spaces ignored, Crockford's look-alikes accepted. None if it is cut
    /// off or mistyped (the check fails).
    pub fn parse(text: &str) -> Option<PairingCode> {
        let mut all: u64 = 0;
        let mut n = 0;
        for c in text.chars().filter(|c| !matches!(c, '-' | ' ' | '_' | '.')) {
            let c = match c.to_ascii_uppercase() {
                'O' => '0',
                'I' | 'L' => '1',
                c => c,
            };
            let d = ALPHABET.iter().position(|a| *a as char == c)? as u64;
            all = (all << 5) | d;
            n += 1;
            if n > 12 {
                return None;
            }
        }
        if n != 12 {
            return None;
        }
        let (v, check) = (all >> 10, all & 0x3FF);
        (check == Self::check(v)).then_some(PairingCode(v))
    }

    /// The three keys both PCs derive (Argon2id, then BLAKE3's key derivation).
    pub fn keys(&self) -> Result<Keys> {
        let stretched = backup::derive_key(&self.0.to_le_bytes(), b"shardline transfer v1", KdfParams::PAIRING)?;
        Ok(Keys {
            rendezvous: SecretKey::from_bytes(&blake3::derive_key("shardline transfer v1 rendezvous", &stretched)),
            proof: blake3::derive_key("shardline transfer v1 proof", &stretched),
            seal: blake3::derive_key("shardline transfer v1 seal", &stretched),
        })
    }
}

/// What a pairing code unlocks.
pub struct Keys {
    pub rendezvous: SecretKey,
    proof: [u8; 32],
    seal: [u8; 32],
}

impl Keys {
    fn proof_for(&self, dialer: &[u8; 32]) -> [u8; 32] {
        *blake3::keyed_hash(&self.proof, &[b"proof".as_slice(), dialer].concat()).as_bytes()
    }
}

#[derive(Serialize, Deserialize)]
struct Hello {
    v: u32,
    #[serde(with = "crate::hex::array")]
    proof: [u8; 32],
    device: DeviceId,
}

#[derive(Serialize, Deserialize)]
struct Ack {
    ok: bool,
    error: Option<String>,
    device: DeviceId,
}

/// The old PC: listen for the new PC (until `wait` runs out), check its proof, send the bundle, and wait for its OK.
/// `ready` gets the address the old PC listens on once it is reachable (tests pass it to the new PC; on the
/// internet the code alone is enough). Returns the new PC's device id.
pub async fn send(
    code: PairingCode,
    bundle: &Bundle,
    net: Net,
    wait: Duration,
    ready: impl FnOnce(EndpointAddr),
) -> Result<DeviceId> {
    let keys = tokio::task::spawn_blocking(move || code.keys()).await??;
    let endpoint = net::bind(keys.rendezvous.clone(), vec![ALPN.to_vec()], net).await?;
    let result = timeout(wait, async {
        if net == Net::Internet {
            // Reachable through a relay (and published) before the code is any use.
            timeout(Duration::from_secs(30), endpoint.online()).await.map_err(|_| anyhow!("no network"))?;
        }
        ready(net::dial_addr(&endpoint, net));
        // Handshakes that fail (a dialer that expected another key: a mistyped code) are not attempts.
        let conn = loop {
            let incoming = endpoint.accept().await.ok_or_else(|| anyhow!("closed"))?;
            if let Ok(conn) = incoming.await {
                break conn;
            }
        };
        let dialer = *conn.remote_id().as_bytes();
        let (mut tx, mut rx) = conn.accept_bi().await?;
        let hello: Hello = serde_json::from_slice(&net::read_frame(&mut rx, 4096).await?)?;
        if hello.proof != keys.proof_for(&dialer) {
            conn.close(1u32.into(), b"wrong proof");
            bail!("Someone reached this transfer without the code. It was stopped: start a new one.");
        }
        let plain = serde_json::to_vec(bundle)?;
        let nonce: [u8; 24] = crate::random_bytes();
        let mut frame = nonce.to_vec();
        frame.extend_from_slice(&backup::seal_with(&keys.seal, &nonce, &plain, SEAL_AAD)?);
        net::write_frame(&mut tx, &frame).await?;
        let ack: Ack = serde_json::from_slice(&net::read_frame(&mut rx, 4096).await?)?;
        conn.close(0u32.into(), b"done");
        if !ack.ok {
            bail!("The other PC could not take the account: {}", ack.error.unwrap_or_default());
        }
        Ok(ack.device)
    })
    .await
    .unwrap_or_else(|_| Err(anyhow!("The code expired before the other PC used it.")));
    endpoint.close().await;
    result
}

/// The new PC: dial the old PC by the code (`hint`: its address, tests only), take the bundle, `install` it, and
/// tell the old PC how that went. Returns the bundle.
pub async fn receive(
    code: PairingCode,
    net: Net,
    hint: Option<EndpointAddr>,
    device: DeviceId,
    wait: Duration,
    install: impl FnOnce(&Bundle) -> Result<()>,
) -> Result<Bundle> {
    let keys = tokio::task::spawn_blocking(move || code.keys()).await??;
    let endpoint = net::bind(SecretKey::generate(), Vec::new(), net).await?;
    let me = *endpoint.id().as_bytes();
    let addr = match hint {
        Some(h) => EndpointAddr::new(keys.rendezvous.public()).with_addrs(h.addrs),
        None => EndpointAddr::new(keys.rendezvous.public()),
    };
    let result = timeout(wait, async {
        let conn = endpoint
            .connect(addr, ALPN)
            .await
            .map_err(|_| anyhow!("No PC is waiting with this code. Check the code, and that the other PC shows it."))?;
        let (mut tx, mut rx) = conn.open_bi().await?;
        let hello = Hello { v: 1, proof: keys.proof_for(&me), device };
        net::write_frame(&mut tx, &serde_json::to_vec(&hello)?).await?;
        let frame = net::read_frame(&mut rx, MAX_BUNDLE).await?;
        let (nonce, sealed) = frame.split_at_checked(24).ok_or_else(|| anyhow!("a garbled answer"))?;
        let nonce: [u8; 24] = nonce.try_into()?;
        let plain =
            backup::open_with(&keys.seal, &nonce, sealed, SEAL_AAD).ok_or_else(|| anyhow!("a garbled answer"))?;
        let bundle: Bundle = serde_json::from_slice(&plain)?;
        let installed = install(&bundle);
        let ack = Ack { ok: installed.is_ok(), error: installed.as_ref().err().map(|e| format!("{e:#}")), device };
        net::write_frame(&mut tx, &serde_json::to_vec(&ack)?).await?;
        let _ = tx.finish();
        // The old PC closes the link once it has the answer.
        let _ = timeout(Duration::from_secs(5), conn.closed()).await;
        installed.map(|()| bundle)
    })
    .await
    .unwrap_or_else(|_| Err(anyhow!("The other PC did not answer in time.")));
    endpoint.close().await;
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::files::PROFILE;
    use std::collections::BTreeMap;

    fn bundle() -> Bundle {
        let mut files = BTreeMap::new();
        files.insert(PROFILE.to_string(), "(name: \"WREN\")".to_string());
        Bundle { format: 1, account_secret: [3; 32], files, newest: None, created_ms: 1 }
    }

    #[test]
    fn codes_read_back_and_typos_are_caught() {
        for _ in 0..50 {
            let c = PairingCode::random();
            let t = c.text();
            assert_eq!(t.len(), 14, "{t}");
            assert_eq!(t.matches('-').count(), 2);
            assert_eq!(PairingCode::parse(&t), Some(c));
            assert_eq!(PairingCode::parse(&t.to_lowercase().replace('-', " ")), Some(c), "any case and spacing");
            assert_eq!(PairingCode::parse(&t.replace('0', "O").replace('1', "I")), Some(c), "look-alikes");
            assert_eq!(PairingCode::parse(&t[..t.len() - 1]), None, "cut off");
            assert_eq!(PairingCode::parse(&format!("{t}X")), None, "too long");
        }
        // A single wrong character fails the 10-bit check (all but 1 in 1024; this one is fixed and passes).
        let c = PairingCode(0x2_3456_789A_BCDE & ((1 << 50) - 1));
        let t: Vec<char> = c.text().chars().collect();
        let mut caught = 0;
        for i in [0, 2, 5, 7, 10, 12] {
            let mut w = t.clone();
            w[i] = if w[i] == 'A' { 'B' } else { 'A' };
            if PairingCode::parse(&w.into_iter().collect::<String>()).is_none() {
                caught += 1;
            }
        }
        assert!(caught >= 5, "typos are caught ({caught} of 6)");
        assert_eq!(PairingCode::parse("UUUU-UUUU-UUUU"), None);
    }

    /// The pairing-code transfer over a local loopback link: a wrong code finds no one, the right one moves the
    /// account, and the old PC learns the new PC's device.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn the_account_moves_over_a_loopback_link() {
        let code = PairingCode::random();
        let sent = bundle();
        let (addr_tx, addr_rx) = tokio::sync::oneshot::channel();
        let old = {
            let sent = sent.clone();
            tokio::spawn(async move {
                send(code, &sent, Net::Local, Duration::from_secs(30), move |a| {
                    let _ = addr_tx.send(a);
                })
                .await
            })
        };
        let addr = addr_rx.await.unwrap();

        // A wrong code derives another rendezvous key: the TLS handshake fails, nothing is installed.
        let wrong = PairingCode::random();
        let mut installed = false;
        let r = receive(wrong, Net::Local, Some(addr.clone()), DeviceId([9; 16]), Duration::from_secs(10), |_| {
            installed = true;
            Ok(())
        })
        .await;
        assert!(r.is_err() && !installed, "{r:?}");

        // The right code.
        let mut got = None;
        let r = receive(code, Net::Local, Some(addr), DeviceId([2; 16]), Duration::from_secs(20), |b| {
            got = Some(b.clone());
            Ok(())
        })
        .await
        .unwrap();
        assert_eq!(r, sent);
        assert_eq!(got, Some(sent));
        assert_eq!(old.await.unwrap().unwrap(), DeviceId([2; 16]), "the old PC hears who took it");
    }

    /// Someone who reached the rendezvous id without the code (a relay sees it) can't take the account.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn a_dialer_without_the_code_gets_nothing() {
        let code = PairingCode::random();
        let (addr_tx, addr_rx) = tokio::sync::oneshot::channel();
        let old = tokio::spawn(async move {
            send(code, &bundle(), Net::Local, Duration::from_secs(30), move |a| {
                let _ = addr_tx.send(a);
            })
            .await
        });
        let addr = addr_rx.await.unwrap();
        let ep = net::bind(SecretKey::generate(), Vec::new(), Net::Local).await.unwrap();
        let conn = ep.connect(addr, ALPN).await.unwrap();
        let (mut tx, mut rx) = conn.open_bi().await.unwrap();
        let hello = Hello { v: 1, proof: [0; 32], device: DeviceId([6; 16]) };
        net::write_frame(&mut tx, &serde_json::to_vec(&hello).unwrap()).await.unwrap();
        assert!(net::read_frame(&mut rx, MAX_BUNDLE).await.is_err(), "no bundle");
        let err = old.await.unwrap().unwrap_err().to_string();
        assert!(err.contains("without the code"), "{err}");
        ep.close().await;
    }
}
