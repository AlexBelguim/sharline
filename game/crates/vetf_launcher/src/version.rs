//! Release versions: one to four dot-separated numbers ("0.1.0", "1.2.10"), compared numerically with missing
//! parts counted as 0, so "1.2" == "1.2.0" < "1.2.1" < "1.10".

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::cmp::Ordering;
use std::fmt;

#[derive(Clone, Debug)]
pub struct Version {
    parts: Vec<u64>,
    text: String,
}

impl Version {
    /// Parse a version. Rejects anything but 1-4 numeric parts of at most 9 digits each.
    pub fn parse(text: &str) -> Option<Self> {
        let text = text.trim();
        let parts: Vec<u64> = text
            .split('.')
            .map(|p| {
                if p.is_empty() || p.len() > 9 || !p.bytes().all(|b| b.is_ascii_digit()) {
                    None
                } else {
                    p.parse().ok()
                }
            })
            .collect::<Option<_>>()?;
        if parts.is_empty() || parts.len() > 4 {
            return None;
        }
        // Canonical text: no leading zeros ("01.2" is stored as "1.2").
        let text = parts.iter().map(u64::to_string).collect::<Vec<_>>().join(".");
        Some(Self { parts, text })
    }

    pub fn as_str(&self) -> &str {
        &self.text
    }

    /// The next version: the last part plus one, padded to three parts ("1" -> "1.0.1", "0.1.9" -> "0.1.10").
    pub fn bump(&self) -> Self {
        let mut parts = self.parts.clone();
        while parts.len() < 3 {
            parts.push(0);
        }
        *parts.last_mut().expect("non-empty") += 1;
        let text = parts.iter().map(u64::to_string).collect::<Vec<_>>().join(".");
        Self { parts, text }
    }

    fn part(&self, i: usize) -> u64 {
        self.parts.get(i).copied().unwrap_or(0)
    }
}

/// The version to suggest for the next release: one above the highest known, or 0.1.0 for the first.
pub fn next_version<'a>(known: impl IntoIterator<Item = &'a Version>) -> Version {
    known.into_iter().max().map(Version::bump).unwrap_or_else(|| Version::parse("0.1.0").expect("valid"))
}

impl Ord for Version {
    fn cmp(&self, other: &Self) -> Ordering {
        let n = self.parts.len().max(other.parts.len());
        (0..n).map(|i| self.part(i).cmp(&other.part(i))).find(|o| o.is_ne()).unwrap_or(Ordering::Equal)
    }
}

impl PartialOrd for Version {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq for Version {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl Eq for Version {}

impl std::hash::Hash for Version {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        // Equal versions ("1.2" and "1.2.0") must hash alike: leave out trailing zeros.
        let len = self.parts.iter().rposition(|p| *p != 0).map_or(0, |i| i + 1);
        self.parts[..len].hash(state);
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.text)
    }
}

impl std::str::FromStr for Version {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::parse(s).ok_or_else(|| format!("{s:?} is not a version (use numbers like 0.1.0)"))
    }
}

impl Serialize for Version {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&self.text)
    }
}

impl<'de> Deserialize<'de> for Version {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let s = String::deserialize(d)?;
        Self::parse(&s).ok_or_else(|| serde::de::Error::custom(format!("invalid version {s:?}")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(s: &str) -> Version {
        Version::parse(s).unwrap()
    }

    #[test]
    fn ordering_is_numeric() {
        assert!(v("0.1.9") < v("0.1.10"));
        assert!(v("0.2") > v("0.1.99"));
        assert!(v("1.10") > v("1.9.9"));
        assert_eq!(v("1.2"), v("1.2.0"));
        assert!(v("1.2.0.1") > v("1.2"));
        let mut list = [v("0.10.0"), v("0.2.0"), v("0.9.1"), v("0.9")];
        list.sort();
        let names: Vec<_> = list.iter().map(Version::as_str).collect();
        assert_eq!(names, ["0.2.0", "0.9", "0.9.1", "0.10.0"]);
    }

    #[test]
    fn parse_rejects_junk_and_canonicalises() {
        for bad in ["", "1.", ".1", "a.b", "1.2.3.4.5", "1..2", "-1", "1.2-beta", "1 .2", "1234567890"] {
            assert!(Version::parse(bad).is_none(), "{bad:?} parsed");
        }
        assert_eq!(v(" 01.002.3 ").as_str(), "1.2.3");
    }

    #[test]
    fn bump_and_next() {
        assert_eq!(v("0.1.9").bump().as_str(), "0.1.10");
        assert_eq!(v("1").bump().as_str(), "1.0.1");
        assert_eq!(v("2.3.4.5").bump().as_str(), "2.3.4.6");
        assert_eq!(next_version([]).as_str(), "0.1.0");
        let known = [v("0.1.2"), v("0.3.0"), v("0.2.7")];
        assert_eq!(next_version(&known).as_str(), "0.3.1");
    }

    #[test]
    fn serde_as_string() {
        let json = serde_json::to_string(&v("1.2.3")).unwrap();
        assert_eq!(json, "\"1.2.3\"");
        assert_eq!(serde_json::from_str::<Version>(&json).unwrap(), v("1.2.3"));
        assert!(serde_json::from_str::<Version>("\"x\"").is_err());
    }
}
