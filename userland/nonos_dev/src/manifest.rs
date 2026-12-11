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

//! The manifest of an app, read whole or refused:
//!
//! ```text
//! # app.manifest
//! name: notes
//! language: rust
//! needs: run, keep its own files
//! may ask for: use the network
//! ```
//!
//! `needs` is what the app is granted when it starts, and must include
//! `run`; `may ask for` is what the person may grant it at the console, one
//! capability at a time, and may be left out. A phrase is in one list once.

use alloc::string::String;

use crate::lang::Language;
use crate::refused::{Refused, Why};
use crate::words::bits_of;

/// The most a manifest holds, and an app name at its longest.
pub const MAX_MANIFEST: usize = 4096;
pub const NAME_MAX: usize = 32;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Manifest {
    pub name: String,
    pub language: Language,
    /// Granted when it starts.
    pub required: u64,
    /// Granted only as the person grants each at the console.
    pub optional: u64,
}

struct Seen {
    name: Option<String>,
    language: Option<Language>,
    needs: Option<u64>,
    asks: Option<u64>,
}

pub fn parse(bytes: &[u8]) -> Result<Manifest, Refused> {
    let whole = |why| Refused { why, line: 0 };
    let text = core::str::from_utf8(bytes).ok().filter(|_| bytes.len() <= MAX_MANIFEST);
    let text = text.ok_or(whole(Why::TooLarge))?;
    let mut seen = Seen { name: None, language: None, needs: None, asks: None };
    for (i, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        field(&mut seen, line).map_err(|why| Refused { why, line: i + 1 })?;
    }
    let (Some(name), Some(language), Some(required)) = (seen.name, seen.language, seen.needs)
    else {
        return Err(whole(Why::Missing));
    };
    let optional = seen.asks.unwrap_or(0);
    if required & optional != 0 {
        return Err(whole(Why::Repeated));
    }
    let run = bits_of("run").unwrap_or(0);
    if required & run != run {
        return Err(whole(Why::Missing));
    }
    Ok(Manifest { name, language, required, optional })
}

fn field(seen: &mut Seen, line: &str) -> Result<(), Why> {
    let (key, value) = line.split_once(':').ok_or(Why::NotAField)?;
    let value = value.trim();
    match key.trim() {
        "name" => put(&mut seen.name, name(value)?),
        "language" => put(&mut seen.language, Language::parse(value).ok_or(Why::UnknownLanguage)?),
        "needs" => put(&mut seen.needs, phrases(value)?),
        "may ask for" => put(&mut seen.asks, phrases(value)?),
        _ => Err(Why::UnknownKey),
    }
}

fn put<T>(slot: &mut Option<T>, v: T) -> Result<(), Why> {
    match slot.replace(v) {
        Some(_) => Err(Why::Twice),
        None => Ok(()),
    }
}

fn name(value: &str) -> Result<String, Why> {
    let ok = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-';
    let fits = (1..=NAME_MAX).contains(&value.len()) && value.chars().all(ok);
    match fits && !value.starts_with('-') {
        true => Ok(String::from(value)),
        false => Err(Why::BadName),
    }
}

/// The bits of a comma-separated list of phrases, each known and named once.
fn phrases(value: &str) -> Result<u64, Why> {
    let mut bits = 0u64;
    for phrase in value.split(',').map(str::trim) {
        let b = bits_of(phrase).ok_or(Why::UnknownWords)?;
        if bits & b != 0 {
            return Err(Why::Repeated);
        }
        bits |= b;
    }
    Ok(bits)
}
