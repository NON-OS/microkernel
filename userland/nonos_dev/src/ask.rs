// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

//! What `nonos dev ask NAME PHRASE` writes: the manifest with one phrase
//! asked for at the console rather than held from the start. A phrase the
//! app needs moves from `needs` to `may ask for`; a phrase in neither list
//! is added to `may ask for`. Every other line, comments included, is kept
//! as written, so a person who edits the file by hand finds it as they left
//! it. The result reads back through `parse`, or nothing is written.

use alloc::string::String;
use alloc::vec::Vec;

use crate::{bits_of, parse, Manifest, Refused};

/// Why a phrase was not moved, for the line the Terminal prints.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotAsked {
    /// The manifest does not read as it stands, or would not after.
    Manifest(Refused),
    /// No phrase of words.rs is spelled that way.
    Unknown,
    /// `run` is needed by every app.
    Run,
    /// `may ask for` holds it already.
    AskedAlready,
}

const NEEDS: &str = "needs";
const ASKS: &str = "may ask for";

/// `text` with `phrase` asked for at the console, and the manifest it reads as.
pub fn ask(text: &[u8], phrase: &str) -> Result<(String, Manifest), NotAsked> {
    let m = parse(text).map_err(NotAsked::Manifest)?;
    let bit = bits_of(phrase).ok_or(NotAsked::Unknown)?;
    if bits_of("run") == Some(bit) {
        return Err(NotAsked::Run);
    }
    if m.optional & bit == bit {
        return Err(NotAsked::AskedAlready);
    }
    // parse took it, so it is UTF-8 and holds a needs line.
    let text = core::str::from_utf8(text).unwrap_or("");
    let mut lines: Vec<String> = text.lines().map(String::from).collect();
    let at = |lines: &[String], key: &str| lines.iter().position(|l| key_of(l) == Some(key));
    let Some(needs) = at(&lines, NEEDS) else { return Err(NotAsked::Unknown) };
    if m.required & bit == bit {
        let kept: Vec<&str> = list(&lines[needs]).filter(|p| *p != phrase).collect();
        lines[needs] = alloc::format!("{NEEDS}: {}", kept.join(", "));
    }
    match at(&lines, ASKS) {
        Some(i) => {
            let mut asks: Vec<&str> = list(&lines[i]).collect();
            asks.push(phrase);
            lines[i] = alloc::format!("{ASKS}: {}", asks.join(", "));
        }
        None => lines.insert(needs + 1, alloc::format!("{ASKS}: {phrase}")),
    }
    let mut out = lines.join("\n");
    out.push('\n');
    let read = parse(out.as_bytes()).map_err(NotAsked::Manifest)?;
    Ok((out, read))
}

/// The key of a field line as `parse` reads it; None for a comment.
fn key_of(line: &str) -> Option<&str> {
    let line = line.trim();
    if line.starts_with('#') {
        return None;
    }
    line.split_once(':').map(|(k, _)| k.trim())
}

/// The phrases of the field line `line`.
fn list(line: &str) -> impl Iterator<Item = &str> {
    let rest = line.split_once(':').map_or("", |(_, v)| v);
    rest.split(',').map(str::trim).filter(|p| !p.is_empty())
}
