//! The display name (`profile.ron`), with the game's rules (`val_etf::first_run::validate_name`): 3-16 characters of
//! ASCII letters and digits, space, `-`, `_` and `.`, trimmed, single spaces, upper case. The ID never changes; the
//! name can change at any time. Until one is picked the name is `UNKNOWN`, never the operating system's user name.

use crate::files::{self, PROFILE};
use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::path::Path;

pub const MIN: usize = 3;
pub const MAX: usize = 16;
/// The name before one is picked.
pub const UNNAMED: &str = "UNKNOWN";

pub fn char_ok(c: char) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, ' ' | '-' | '_' | '.')
}

fn tidy(raw: &str) -> String {
    raw.split(' ').filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" ").to_uppercase()
}

/// A typed name as the game keeps it, or the help line saying why it can't be used.
pub fn validate(raw: &str) -> Result<String, String> {
    if let Some(c) = raw.chars().find(|c| !char_ok(*c)) {
        return Err(if c.is_whitespace() || c.is_control() {
            "Use only letters, digits, plain spaces and - _ .".into()
        } else {
            format!("“{c}” is not allowed: use letters, digits, spaces and - _ .")
        });
    }
    let name = tidy(raw);
    match name.chars().count() {
        0 => Err(format!("{MIN}–{MAX} characters: letters, digits, spaces and - _ .")),
        n if n < MIN => Err(format!("Too short: use at least {MIN} characters.")),
        n if n > MAX => Err(format!("Too long: use at most {MAX} characters.")),
        _ => Ok(name),
    }
}

#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
struct Profile {
    name: String,
}

/// The display name saved in `dir` (`UNKNOWN` if none is saved or it is unusable).
pub fn read(dir: &Path) -> String {
    let p: Profile = files::read_ron(dir, PROFILE).unwrap_or_default();
    let kept: String =
        p.name.chars().map(|c| if c.is_whitespace() { ' ' } else { c }).filter(|c| char_ok(*c)).collect();
    let name: String = tidy(&kept).chars().take(MAX).collect();
    let name = name.trim_end();
    if name.is_empty() { UNNAMED.to_string() } else { name.to_string() }
}

/// Check and save a new display name in `dir`; returns it as kept.
pub fn write(dir: &Path, raw: &str) -> Result<String, String> {
    let name = validate(raw)?;
    files::write_ron(dir, PROFILE, &Profile { name: name.clone() }).map_err(|e| format!("Not saved: {e:#}"))?;
    Ok(name)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutil::TempDir;

    #[test]
    fn names_follow_the_games_rules() {
        assert_eq!(validate(" kestrel  7 "), Ok("KESTREL 7".into()));
        assert_eq!(validate("a.b  c-d"), Ok("A.B C-D".into()));
        assert!(validate("ab").is_err() && validate("ABCDEFGHIJKLMNOPQ").is_err() && validate("ash!").is_err());
        assert!(validate("   ").unwrap_err().contains("3–16"));
        let dir = TempDir::new("names");
        assert_eq!(read(dir.path()), "UNKNOWN", "never the OS user name");
        assert_eq!(write(dir.path(), "wren"), Ok("WREN".into()));
        assert_eq!(read(dir.path()), "WREN");
        assert!(write(dir.path(), "x").is_err());
        assert_eq!(read(dir.path()), "WREN", "a refused name changes nothing");
        std::fs::write(dir.path().join(PROFILE), "(name: \"  odd  name!! \")").unwrap();
        assert_eq!(read(dir.path()), "ODD NAME");
    }
}
