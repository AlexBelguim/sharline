//! The launcher's wire protocol, on its own ALPN over iroh QUIC connections.
//!
//! Each request is one bidirectional stream: the asker writes one length-prefixed JSON frame (`Envelope`) and
//! finishes its side; the answer is one frame (`Response`), followed for `GetFile` by the raw file bytes from
//! the requested offset to the end. Either side of a connection may ask; both serve.
//!
//! - `Ping` swaps status (name, versions, download progress) and peer addresses (peer exchange), so every
//!   launcher of the same release finds the others through any one of them.
//! - `GetManifest` returns a signed manifest; the asker verifies it against the release key itself.
//! - `GetFile` returns a file by content hash from an offset (downloads resume); the asker checks the hash.

use crate::manifest::SignedManifest;
use anyhow::{Result, bail};
use iroh::EndpointAddr;
use iroh::endpoint::{RecvStream, SendStream};
use serde::{Deserialize, Serialize, de::DeserializeOwned};

pub const ALPN: &[u8] = b"shardline/launcher/1";
/// Largest request or response frame (a manifest of a few thousand files fits easily).
pub const MAX_FRAME: usize = 8 * 1024 * 1024;

/// Every request names the swarm (derived from the release public key), so launchers of different
/// releases never mix.
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Envelope {
    pub swarm: String,
    pub request: Request,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum Request {
    Ping(Hello),
    GetManifest { version: Option<String> },
    GetFile { hash: String, offset: u64 },
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum Response {
    Pong {
        hello: Hello,
        peers: Vec<EndpointAddr>,
    },
    Manifest(Option<SignedManifest>),
    /// The file's full size; the bytes from the requested offset follow on the stream.
    File {
        size: u64,
    },
    NotFound,
    Refused(String),
}

/// A launcher's status, as other launchers see it.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct Hello {
    pub launcher_version: String,
    pub name: String,
    /// Where to reach this launcher (its id, relay and direct addresses).
    pub addr: EndpointAddr,
    /// The newest version it has complete on disk.
    pub has: Option<String>,
    /// The newest signed manifest it knows (it can pass the manifest on even before downloading).
    pub knows: Option<String>,
    pub current: Option<String>,
    pub downloading: Option<Downloading>,
    /// Whether it serves files ("keep sharing while open").
    pub sharing: bool,
    pub publisher: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct Downloading {
    pub version: String,
    pub done: u64,
    pub total: u64,
}

/// The swarm id for a release key: a hash, so it can be compared without the key itself.
pub fn swarm_id(release_key: &iroh::PublicKey) -> String {
    let mut h = blake3::Hasher::new();
    h.update(b"SHARDLINE swarm v1\n");
    h.update(release_key.as_bytes());
    h.finalize().to_hex()[..32].to_string()
}

pub async fn write_frame<T: Serialize>(send: &mut SendStream, value: &T) -> Result<()> {
    let bytes = serde_json::to_vec(value)?;
    if bytes.len() > MAX_FRAME {
        bail!("frame too large ({} bytes)", bytes.len());
    }
    send.write_all(&(bytes.len() as u32).to_le_bytes()).await?;
    send.write_all(&bytes).await?;
    Ok(())
}

pub async fn read_frame<T: DeserializeOwned>(recv: &mut RecvStream) -> Result<T> {
    let mut len = [0u8; 4];
    recv.read_exact(&mut len).await?;
    let len = u32::from_le_bytes(len) as usize;
    if len > MAX_FRAME {
        bail!("frame too large ({len} bytes)");
    }
    let mut buf = vec![0u8; len];
    recv.read_exact(&mut buf).await?;
    Ok(serde_json::from_slice(&buf)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn swarm_ids_differ_per_key() {
        let a = iroh::SecretKey::from_bytes(&[1; 32]).public();
        let b = iroh::SecretKey::from_bytes(&[2; 32]).public();
        assert_eq!(swarm_id(&a), swarm_id(&a));
        assert_ne!(swarm_id(&a), swarm_id(&b));
        assert_eq!(swarm_id(&a).len(), 32);
    }

    #[test]
    fn messages_round_trip_as_json() {
        let id = iroh::SecretKey::from_bytes(&[5; 32]).public();
        let addr = EndpointAddr::new(id).with_ip_addr("127.0.0.1:4000".parse().unwrap());
        let hello = Hello {
            launcher_version: "1.0.0".into(),
            name: "Friend".into(),
            addr: addr.clone(),
            has: Some("0.1.0".into()),
            knows: Some("0.1.1".into()),
            current: Some("0.1.0".into()),
            downloading: Some(Downloading { version: "0.1.1".into(), done: 5, total: 10 }),
            sharing: true,
            publisher: false,
        };
        let msg = Response::Pong { hello: hello.clone(), peers: vec![addr.clone()] };
        let back: Response = serde_json::from_slice(&serde_json::to_vec(&msg).unwrap()).unwrap();
        match back {
            Response::Pong { hello: h, peers } => {
                assert_eq!(h, hello);
                assert_eq!(peers, vec![addr]);
            }
            other => panic!("{other:?}"),
        }
        let req = Envelope { swarm: "s".into(), request: Request::GetFile { hash: "a".repeat(64), offset: 7 } };
        let back: Envelope = serde_json::from_slice(&serde_json::to_vec(&req).unwrap()).unwrap();
        assert!(matches!(back.request, Request::GetFile { offset: 7, .. }));
    }
}
