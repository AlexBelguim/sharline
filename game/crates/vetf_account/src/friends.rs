//! The bits of the game's friends protocol (`val_etf::social::wire`, ALPN `shardline/friends/1`) the launcher speaks:
//! who knows this player ([`forget_targets`]) and telling them to forget it ([`tell_forget`]).
//!
//! One request per QUIC stream, as JSON: `{"kind":"forget","proof":{…}}`. An updated game answers `{"kind":"ok"}`; a
//! game from before accounts answers `{"kind":"bad"}` (it does not know the request) and keeps its data.

use crate::forget::Forget;
use crate::net::{self, Net};
use iroh::{EndpointAddr, EndpointId, SecretKey};
use serde::Deserialize;
use std::collections::HashMap;
use std::path::Path;
use std::time::Duration;
use tokio::task::JoinSet;
use tokio::time::timeout;

pub const ALPN: &[u8] = b"shardline/friends/1";
const MAX_MESSAGE: usize = 4096;

/// A friend, request or blocked entry of `friends.ron` (the key is always there).
#[derive(Deserialize, Default)]
#[serde(default)]
struct Entry {
    key: String,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct Book {
    friends: Vec<Entry>,
    incoming: Vec<Entry>,
    outgoing: Vec<Entry>,
}

/// A player of a history record (bots and old builds have no key).
#[derive(Deserialize, Default)]
#[serde(default)]
struct Line {
    key: Option<String>,
    bot: bool,
}

#[derive(Deserialize)]
struct Record {
    #[serde(default)]
    players: Vec<Line>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct History {
    records: Vec<Record>,
}

/// Every player whose game holds this player's name and ID: friends, requests both ways, and the players in the
/// match history (not bots). `me` is left out. In that order, without repeats.
pub fn forget_targets(dir: &Path, me: &[u8; 32]) -> Vec<[u8; 32]> {
    let book: Book = crate::files::read_ron(dir, crate::files::FRIENDS).unwrap_or_default();
    let history: History = crate::files::read_ron(dir, crate::files::HISTORY).unwrap_or_default();
    let keys = book
        .friends
        .iter()
        .chain(&book.incoming)
        .chain(&book.outgoing)
        .map(|e| e.key.as_str())
        .chain(
            history.records.iter().flat_map(|r| r.players.iter().filter(|p| !p.bot)).filter_map(|l| l.key.as_deref()),
        )
        .filter_map(crate::hex::decode::<32>);
    let mut out: Vec<[u8; 32]> = Vec::new();
    for k in keys {
        if k != *me && !out.contains(&k) {
            out.push(k);
        }
    }
    out
}

/// How telling the players went.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ForgetReport {
    /// Their game said it forgot us.
    pub told: Vec<[u8; 32]>,
    /// Their game answered but does not know the request (a build from before accounts).
    pub old_build: Vec<[u8; 32]>,
    /// No answer (offline, or not reachable in time).
    pub unreachable: Vec<[u8; 32]>,
}

#[derive(Deserialize)]
struct Answer {
    kind: String,
}

async fn tell_one(endpoint: &iroh::Endpoint, addr: EndpointAddr, body: &[u8]) -> Result<bool, String> {
    let conn = endpoint.connect(addr, ALPN).await.map_err(|e| e.to_string())?;
    let (mut tx, mut rx) = conn.open_bi().await.map_err(|e| e.to_string())?;
    tx.write_all(body).await.map_err(|e| e.to_string())?;
    tx.finish().map_err(|e| e.to_string())?;
    let reply = rx.read_to_end(MAX_MESSAGE).await.map_err(|e| e.to_string())?;
    conn.close(0u32.into(), b"bye");
    let answer: Answer = serde_json::from_slice(&reply).map_err(|e| e.to_string())?;
    Ok(answer.kind == "ok")
}

/// Send a signed forget to every target, all at once, each within `each` (`hints`: addresses for local tests).
pub async fn tell_forget(
    account: &SecretKey,
    targets: &[[u8; 32]],
    net: Net,
    hints: &HashMap<[u8; 32], EndpointAddr>,
    each: Duration,
) -> ForgetReport {
    let mut report = ForgetReport::default();
    let endpoint = match net::bind(account.clone(), Vec::new(), net).await {
        Ok(e) => e,
        Err(_) => {
            report.unreachable = targets.to_vec();
            return report;
        }
    };
    let body = serde_json::json!({ "kind": "forget", "proof": Forget::new(account, crate::now_ms()) }).to_string();
    let mut tasks = JoinSet::new();
    for t in targets {
        let Ok(id) = EndpointId::from_bytes(t) else {
            report.unreachable.push(*t);
            continue;
        };
        let addr = hints.get(t).cloned().unwrap_or_else(|| EndpointAddr::new(id));
        let (endpoint, body, t) = (endpoint.clone(), body.clone(), *t);
        tasks.spawn(async move { (t, timeout(each, tell_one(&endpoint, addr, body.as_bytes())).await) });
    }
    while let Some(done) = tasks.join_next().await {
        let Ok((t, result)) = done else { continue };
        match result {
            Ok(Ok(true)) => report.told.push(t),
            Ok(Ok(false)) => report.old_build.push(t),
            _ => report.unreachable.push(t),
        }
    }
    endpoint.close().await;
    report
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutil::TempDir;

    #[test]
    fn everyone_who_knows_us_is_a_target_once() {
        let dir = TempDir::new("targets");
        let (a, b, c, me) = ("aa".repeat(32), "bb".repeat(32), "cc".repeat(32), "ee".repeat(32));
        std::fs::write(
            dir.path().join(crate::files::FRIENDS),
            format!(r#"(friends: [(key: "{a}", name: "A", since: 1, told: true)], incoming: [(key: "{b}", name: "B", at: 1, delivered: true)], outgoing: [], blocked: [(key: "{c}", name: "C", at: 1, delivered: false)], online: true)"#),
        )
        .unwrap();
        std::fs::write(
            dir.path().join(crate::files::HISTORY),
            format!(r#"(records: [(players: [(name: "A", key: Some("{a}"), bot: false), (name: "C", key: Some("{c}"), bot: false), (name: "ME", key: Some("{me}"), bot: false), (name: "X", key: None, bot: true)])])"#),
        )
        .unwrap();
        let got = forget_targets(dir.path(), &[0xEE; 32]);
        assert_eq!(got, vec![[0xAA; 32], [0xBB; 32], [0xCC; 32]], "friends, requests, then history; never me");
        assert!(forget_targets(TempDir::new("none").path(), &[0; 32]).is_empty());
    }

    /// A stand-in friend's game: answers `ok` to a valid forget from the account it names, `bad` otherwise.
    async fn fake_friend(updated: bool) -> (iroh::Endpoint, [u8; 32]) {
        let ep = net::bind(SecretKey::generate(), vec![ALPN.to_vec()], Net::Local).await.unwrap();
        let id = *ep.id().as_bytes();
        let server = ep.clone();
        tokio::spawn(async move {
            while let Some(incoming) = server.accept().await {
                let Ok(conn) = incoming.await else { continue };
                let from = *conn.remote_id().as_bytes();
                let Ok((mut tx, mut rx)) = conn.accept_bi().await else { continue };
                let req = rx.read_to_end(MAX_MESSAGE).await.unwrap_or_default();
                let v: serde_json::Value = serde_json::from_slice(&req).unwrap_or_default();
                let proof: Option<Forget> = serde_json::from_value(v["proof"].clone()).ok();
                let ok = updated && v["kind"] == "forget" && proof.is_some_and(|p| p.verify_from(&from));
                let _ = tx.write_all(if ok { br#"{"kind":"ok"}"# } else { br#"{"kind":"bad"}"# }).await;
                let _ = tx.finish();
                let _ = conn.closed().await;
            }
        });
        (ep, id)
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn friends_are_told_and_the_report_says_who_was_not() {
        let me = SecretKey::from_bytes(&[1; 32]);
        let (new_ep, new_id) = fake_friend(true).await;
        let (old_ep, old_id) = fake_friend(false).await;
        let gone = *SecretKey::from_bytes(&[2; 32]).public().as_bytes();
        let hints: HashMap<_, _> =
            [(new_id, net::dial_addr(&new_ep, Net::Local)), (old_id, net::dial_addr(&old_ep, Net::Local))].into();
        let r = tell_forget(&me, &[new_id, old_id, gone], Net::Local, &hints, Duration::from_secs(5)).await;
        assert_eq!(r.told, vec![new_id]);
        assert_eq!(r.old_build, vec![old_id]);
        assert_eq!(r.unreachable, vec![gone]);
        new_ep.close().await;
        old_ep.close().await;
    }
}
