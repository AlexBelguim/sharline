//! The map kit's engine-free half (DIRECTION_LOG 63-65; `design/systems/MAP_KIT.md`): the pieces' schemas
//! ([`catalog`], read from `assets/data/kit/*.ron`), a placed piece and its collision ([`piece`], [`solids`],
//! [`path_solids`]), the placement tools ([`rules`], expanded by [`expand`] with [`rng`]'s numbers), the kit's
//! checks ([`check`]). The pieces' art is `vetf_art::kit`.
//!
//! A piece builds in its own frame: `s` along its length (local +X), `t` across (local +Y), `z` up from its bottom,
//! the pivot at the middle of the bottom face (the blockout pieces' frame).

pub mod building;
pub mod catalog;
pub mod check;
pub mod expand;
pub mod path_solids;
pub mod piece;
pub mod pins;
pub mod plan;
pub mod rng;
pub mod rules;
pub mod solids;

pub use catalog::{Catalog, Collision, Kind, PieceSchema, Place};
pub use piece::{KitPiece, PlacedPiece};

use serde::{Deserialize, Serialize};
use std::cell::RefCell;
use std::collections::BTreeMap;

/// One setting's value: a number, a switch, text (a paint, a choice, a sign's words) or a list of values.
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Bool(bool),
    Num(f64),
    Text(String),
    List(Vec<Value>),
}

impl Serialize for Value {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        match self {
            Value::Bool(b) => s.serialize_bool(*b),
            Value::Num(n) => s.serialize_f64(*n),
            Value::Text(t) => s.serialize_str(t),
            Value::List(l) => l.serialize(s),
        }
    }
}

impl<'de> Deserialize<'de> for Value {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct V;
        impl<'de> serde::de::Visitor<'de> for V {
            type Value = Value;
            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                write!(f, "a number, true or false, text, or a list of those")
            }
            fn visit_bool<E>(self, v: bool) -> Result<Value, E> {
                Ok(Value::Bool(v))
            }
            fn visit_i64<E>(self, v: i64) -> Result<Value, E> {
                Ok(Value::Num(v as f64))
            }
            fn visit_u64<E>(self, v: u64) -> Result<Value, E> {
                Ok(Value::Num(v as f64))
            }
            fn visit_f64<E>(self, v: f64) -> Result<Value, E> {
                Ok(Value::Num(v))
            }
            fn visit_str<E>(self, v: &str) -> Result<Value, E> {
                Ok(Value::Text(v.to_string()))
            }
            fn visit_string<E>(self, v: String) -> Result<Value, E> {
                Ok(Value::Text(v))
            }
            fn visit_seq<A: serde::de::SeqAccess<'de>>(self, mut seq: A) -> Result<Value, A::Error> {
                let mut out = Vec::new();
                while let Some(v) = seq.next_element::<Value>()? {
                    out.push(v);
                }
                Ok(Value::List(out))
            }
        }
        d.deserialize_any(V)
    }
}

thread_local! {
    /// Keys a build asked for that its settings do not hold (the "halves agree" test reads it).
    static MISSING: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

/// The keys asked for and not found on this thread since the last call.
pub fn take_missing() -> Vec<String> {
    MISSING.with(|m| std::mem::take(&mut *m.borrow_mut()))
}

/// A piece's settings: key to value. In a map's data only what differs from the schema's defaults; a build gets
/// them complete ([`Catalog::resolve`]).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Settings(pub BTreeMap<String, Value>);

impl Settings {
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
    fn get(&self, key: &str) -> Option<&Value> {
        let v = self.0.get(key);
        if v.is_none() {
            MISSING.with(|m| m.borrow_mut().push(key.to_string()));
        }
        v
    }
    /// A number (0 when the key is missing or not a number).
    pub fn num(&self, key: &str) -> f32 {
        match self.get(key) {
            Some(Value::Num(n)) => *n as f32,
            _ => 0.0,
        }
    }
    pub fn int(&self, key: &str) -> i64 {
        self.num(key).round() as i64
    }
    pub fn flag(&self, key: &str) -> bool {
        matches!(self.get(key), Some(Value::Bool(true)))
    }
    /// Text: a paint's name, a choice, a sign's words ("" when missing).
    pub fn text(&self, key: &str) -> &str {
        match self.get(key) {
            Some(Value::Text(t)) => t,
            _ => "",
        }
    }
    /// A low and a high (`Range` settings).
    pub fn range(&self, key: &str) -> (f32, f32) {
        match self.get(key) {
            Some(Value::List(l)) => match l.as_slice() {
                [Value::Num(a), Value::Num(b)] => (*a as f32, *b as f32),
                _ => (0.0, 0.0),
            },
            _ => (0.0, 0.0),
        }
    }
    pub fn list(&self, key: &str) -> &[Value] {
        match self.get(key) {
            Some(Value::List(l)) => l,
            _ => &[],
        }
    }
}

/// The map's weather and place, which pieces may follow (a drift's lee side, snow on a roof): `map.env`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Env {
    pub wind_from_deg: f32,
    pub snow_m: f32,
    pub wet: f32,
    pub biome: String,
}

impl Default for Env {
    fn default() -> Self {
        Env { wind_from_deg: 0.0, snow_m: 0.0, wet: 0.0, biome: String::new() }
    }
}

/// How much of a piece is built: everything, or without its small parts for a far chunk.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum Detail {
    #[default]
    Full,
    Near,
    Far,
}

/// What a piece's build functions (collision and art) are given.
#[derive(Debug, Clone, Copy)]
pub struct KitCtx<'a> {
    /// The piece's box: length (s), width (t), height (z), metres.
    pub size: [f32; 3],
    /// Complete and in range: every key of the schema is there.
    pub settings: &'a Settings,
    /// From the piece's id and the map's seed: the same on every machine.
    pub seed: u32,
    pub env: &'a Env,
    /// Where the map's wind (`env.wind_from_deg`) blows to in the piece's own frame: degrees counter-clockwise
    /// from its +s. Only for a piece whose `wind` setting is `map`; 0 for every other.
    pub wind_deg: f32,
    pub detail: Detail,
    /// Path pieces: the line in the piece's own frame; area pieces: the outline (z 0).
    pub path: &'a [[f32; 3]],
}

/// FNV-1a over bytes: the kit's stable hash (piece seeds, cache keys). Not `std`'s hasher, whose result may change.
pub fn fnv(bytes: &[u8], seed: u64) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325u64 ^ seed.wrapping_mul(0x9e37_79b9_7f4a_7c15);
    for b in bytes {
        h ^= *b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

#[cfg(test)]
mod tests;
