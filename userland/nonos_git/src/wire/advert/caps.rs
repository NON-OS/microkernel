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
//! The capabilities a server lists after the first ref of its advertisement.

extern crate alloc;

use alloc::string::String;
use alloc::vec::Vec;

use super::super::error::WireError;
use super::super::pkt::{read_pkt, Pkt};

/// The longest capability word kept. Real ones are short (`agent=git/2.43.0`
/// is the longest a stock server sends); a longer word is skipped rather
/// than held, so a server cannot make this keep an unbounded string.
const MAX_CAP: usize = 128;

/// How many capability words are kept. A stock server sends about twenty.
const MAX_CAPS: usize = 64;

/// The capability words of `body`, an advertisement as `parse_advertisement`
/// takes it: the banner, a flush, then the first ref with the capabilities
/// after a NUL. An advertisement whose first ref carries no NUL lists none.
///
/// Only the first ref is read. Capabilities on any later line are not part
/// of the protocol, and a word that is not printable ASCII is refused rather
/// than kept, because these are matched as names and never displayed raw.
pub fn advertised_caps(body: &[u8]) -> Result<Vec<String>, WireError> {
    let mut at = match read_pkt(body)? {
        (Pkt::Data(d), used) if d.starts_with(b"# service=") => used,
        _ => return Err(WireError::NotSmartHttp),
    };
    let mut skipped_flush = false;
    let line = loop {
        let rest = body.get(at..).ok_or(WireError::Truncated)?;
        let (pkt, used) = read_pkt(rest)?;
        at += used;
        match pkt {
            // One flush follows the banner; a second ends an empty listing.
            Pkt::Flush if !skipped_flush => skipped_flush = true,
            Pkt::Flush => return Ok(Vec::new()),
            Pkt::Data(line) => break line,
        }
    };
    let Some(nul) = line.iter().position(|b| *b == 0) else {
        return Ok(Vec::new());
    };
    let list = &line[nul + 1..];
    let list = list.strip_suffix(b"\n").unwrap_or(list);
    let mut caps = Vec::new();
    for word in list.split(|b| *b == b' ') {
        if word.is_empty() || word.len() > MAX_CAP {
            continue;
        }
        if !word.iter().all(|b| b.is_ascii_graphic()) {
            return Err(WireError::RefLine);
        }
        if caps.len() == MAX_CAPS {
            break;
        }
        // All bytes are ASCII, checked above, so this cannot fail.
        caps.push(String::from(core::str::from_utf8(word).map_err(|_| WireError::RefLine)?));
    }
    Ok(caps)
}

/// Whether `caps` lists `name`, as a whole word or as `name=value`.
pub fn has_cap(caps: &[String], name: &str) -> bool {
    caps.iter().any(|c| {
        c == name
            || (c.len() > name.len() && c.starts_with(name) && c.as_bytes()[name.len()] == b'=')
    })
}
