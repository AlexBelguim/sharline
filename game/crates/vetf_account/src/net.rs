//! Iroh endpoints for account work (a transfer, forget messages) and length-prefixed frames on a QUIC stream.

use anyhow::{Context, Result, bail};
use iroh::endpoint::{RecvStream, SendStream, presets};
use iroh::{Endpoint, EndpointAddr, SecretKey};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};

/// Where an endpoint lives.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Net {
    /// The internet: n0 relays and discovery (a peer is dialled by its key alone).
    Internet,
    /// Loopback only, no relays or discovery (tests): peers are dialled at addresses passed along.
    Local,
}

/// An endpoint with `key`, answering `alpns` (none: it only dials out). The game's diagnostic relay override
/// (`VETF_IROH_RELAY_URL`) applies on the internet.
pub async fn bind(key: SecretKey, alpns: Vec<Vec<u8>>, net: Net) -> Result<Endpoint> {
    let ep = match net {
        Net::Internet => {
            let mut b = Endpoint::builder(presets::N0).secret_key(key).alpns(alpns);
            if let Ok(url) = std::env::var("VETF_IROH_RELAY_URL") {
                b = b.relay_mode(iroh::RelayMode::Custom(iroh::RelayMap::try_from_iter([url.as_str()])?));
            }
            b.bind().await?
        }
        Net::Local => {
            Endpoint::builder(presets::Minimal)
                .secret_key(key)
                .alpns(alpns)
                .clear_ip_transports()
                .bind_addr("127.0.0.1:0")?
                .bind()
                .await?
        }
    };
    Ok(ep)
}

/// How to dial `endpoint`: what discovery publishes on the internet, its loopback sockets locally.
pub fn dial_addr(endpoint: &Endpoint, net: Net) -> EndpointAddr {
    match net {
        Net::Internet => endpoint.addr(),
        Net::Local => endpoint.bound_sockets().into_iter().fold(EndpointAddr::new(endpoint.id()), |a, s| {
            let ip = match s.ip() {
                IpAddr::V4(v4) if v4.is_unspecified() => IpAddr::V4(Ipv4Addr::LOCALHOST),
                IpAddr::V6(v6) if v6.is_unspecified() => IpAddr::V6(Ipv6Addr::LOCALHOST),
                ip => ip,
            };
            a.with_ip_addr(SocketAddr::new(ip, s.port()))
        }),
    }
}

/// Send one frame: a 4-byte big-endian length, then the bytes.
pub async fn write_frame(send: &mut SendStream, bytes: &[u8]) -> Result<()> {
    send.write_all(&(bytes.len() as u32).to_be_bytes()).await?;
    send.write_all(bytes).await?;
    Ok(())
}

/// Read one frame of at most `max` bytes.
pub async fn read_frame(recv: &mut RecvStream, max: usize) -> Result<Vec<u8>> {
    let mut len = [0u8; 4];
    recv.read_exact(&mut len).await.context("the other side closed the link")?;
    let len = u32::from_be_bytes(len) as usize;
    if len > max {
        bail!("a message of {len} bytes is too big");
    }
    let mut buf = vec![0u8; len];
    recv.read_exact(&mut buf).await.context("the other side closed the link")?;
    Ok(buf)
}
