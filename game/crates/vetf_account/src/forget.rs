//! "Forget me" (ACCOUNTS.md section 6.1): before an account's data is deleted, its PC asks every player whose game
//! holds its name and ID to forget it. The message is signed by the account key, so a game can check it whoever
//! passes it on; over the friends protocol the connection's own key must match too.

use iroh::{PublicKey, SecretKey, Signature};
use serde::{Deserialize, Serialize};

const CONTEXT: &[u8] = b"shardline/forget/1";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Forget {
    #[serde(with = "crate::hex::array")]
    pub account: [u8; 32],
    pub issued_ms: u64,
    #[serde(with = "crate::hex::array")]
    pub sig: [u8; 64],
}

impl Forget {
    fn signable(account: &[u8; 32], issued_ms: u64) -> Vec<u8> {
        let mut m = Vec::with_capacity(CONTEXT.len() + 40);
        m.extend_from_slice(CONTEXT);
        m.extend_from_slice(account);
        m.extend_from_slice(&issued_ms.to_be_bytes());
        m
    }

    pub fn new(key: &SecretKey, issued_ms: u64) -> Forget {
        let account = *key.public().as_bytes();
        let sig = key.sign(&Self::signable(&account, issued_ms)).to_bytes();
        Forget { account, issued_ms, sig }
    }

    /// The signature checks against the account key it names.
    pub fn verify(&self) -> bool {
        let Ok(key) = PublicKey::from_bytes(&self.account) else { return false };
        key.verify(&Self::signable(&self.account, self.issued_ms), &Signature::from_bytes(&self.sig)).is_ok()
    }

    /// Valid and sent by the account itself (`from`: the connection's proven key).
    pub fn verify_from(&self, from: &[u8; 32]) -> bool {
        self.account == *from && self.verify()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_account_itself_can_ask_to_be_forgotten() {
        let k = SecretKey::from_bytes(&[1; 32]);
        let me = *k.public().as_bytes();
        let f = Forget::new(&k, 1000);
        assert!(f.verify() && f.verify_from(&me));
        let stranger = *SecretKey::from_bytes(&[2; 32]).public().as_bytes();
        assert!(!f.verify_from(&stranger), "someone else passing on my message over their own connection");
        // Someone forging a forget for another player fails the signature.
        let forged = Forget { account: stranger, ..f };
        assert!(!forged.verify());
        let mut bent = f;
        bent.issued_ms += 1;
        assert!(!bent.verify());
        let json = serde_json::to_string(&f).unwrap();
        assert_eq!(serde_json::from_str::<Forget>(&json).unwrap(), f);
    }
}
