//! What the build embedded: the launcher version, the release public key and the bootstrap peers
//! (see `build.rs`). All three live in one marker string so a built exe can be checked by scanning its bytes.

use iroh::{EndpointId, PublicKey};

include!(concat!(env!("OUT_DIR"), "/embedded.rs"));

/// The fields of a launcher identity marker.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LauncherId {
    pub version: String,
    pub release_pubkey: Option<PublicKey>,
    pub bootstrap: Vec<EndpointId>,
}

const PREFIX: &str = "SHARDLINE-LAUNCHER-ID:";

/// Parse a marker (`SHARDLINE-LAUNCHER-ID:v=..;key=..;peers=a,b;end`).
pub fn parse_marker(marker: &str) -> Option<LauncherId> {
    let body = marker.strip_prefix(PREFIX)?.strip_suffix(";end")?;
    let mut version = None;
    let mut key = None;
    let mut peers = Vec::new();
    for part in body.split(';') {
        let (k, v) = part.split_once('=')?;
        match k {
            "v" => version = Some(v.to_string()),
            "key" if !v.is_empty() => key = Some(v.parse::<PublicKey>().ok()?),
            "key" => {}
            "peers" => {
                for p in v.split(',').filter(|p| !p.is_empty()) {
                    peers.push(p.parse::<EndpointId>().ok()?);
                }
            }
            _ => {}
        }
    }
    Some(LauncherId { version: version?, release_pubkey: key, bootstrap: peers })
}

/// This launcher's own identity marker.
pub fn this_launcher() -> LauncherId {
    // black_box keeps the marker bytes in the binary however the optimiser treats this function.
    parse_marker(std::hint::black_box(MARKER)).expect("build.rs writes a valid marker")
}

/// Find and parse the identity marker in a launcher exe's bytes (used before publishing or zipping a build).
pub fn find_marker(exe_bytes: &[u8]) -> Option<LauncherId> {
    // The prefix also appears on its own (this module's constant), so try every occurrence.
    let prefix = PREFIX.as_bytes();
    exe_bytes.windows(prefix.len()).enumerate().filter(|(_, w)| *w == prefix).find_map(|(start, _)| {
        let rest = &exe_bytes[start..exe_bytes.len().min(start + 2048)];
        let end = rest.windows(4).position(|w| w == b";end")? + 4;
        parse_marker(std::str::from_utf8(&rest[..end]).ok()?)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marker_round_trip_and_scan() {
        let key = iroh::SecretKey::from_bytes(&[7; 32]).public();
        let peer = iroh::SecretKey::from_bytes(&[9; 32]).public();
        let marker = format!("{PREFIX}v=1.2.3;key={key};peers={peer};end");
        let id = parse_marker(&marker).unwrap();
        assert_eq!(id.version, "1.2.3");
        assert_eq!(id.release_pubkey, Some(key));
        assert_eq!(id.bootstrap, vec![peer]);

        // The bare prefix (this module's constant) comes before the real marker in a real exe.
        let mut exe = vec![0u8; 100];
        exe.extend_from_slice(PREFIX.as_bytes());
        exe.extend_from_slice(b"\0\0;end\0");
        exe.extend_from_slice(marker.as_bytes());
        exe.extend_from_slice(&[0, 1, 2]);
        assert_eq!(find_marker(&exe), Some(id));

        let empty = parse_marker(&format!("{PREFIX}v=1.0.0;key=;peers=;end")).unwrap();
        assert_eq!(empty.release_pubkey, None);
        assert!(empty.bootstrap.is_empty());
    }

    #[test]
    fn this_launcher_parses() {
        let id = this_launcher();
        assert_eq!(id.version, env!("CARGO_PKG_VERSION"));
    }
}
