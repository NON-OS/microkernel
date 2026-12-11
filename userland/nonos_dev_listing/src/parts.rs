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
//! What varies between two listings of apps built here: the name, the
//! digests, the capabilities in the manifest words, the trailer hash and
//! the four proof anchors, and the free text. Everything else in a listing follows from these
//! (fields.rs), so a key holder rebuilds the listing from them and signs
//! only bytes that rebuild exactly (seal.rs).

use alloc::string::String;
use alloc::vec::Vec;

use nonos_dev::{NAME_MAX, WORDS};

use super::fields::Built;

/// The most text a publisher name or a description may carry.
pub const TEXT_MAX: usize = 280;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Parts {
    pub name: String,
    pub manifest_hash: [u8; 32],
    pub package_hash: [u8; 32],
    pub capabilities: Vec<String>,
    pub recipe: [u8; 32],
    pub tag_hash: [u8; 32],
    pub trailer_hash: [u8; 32],
    pub root: [u8; 32],
    pub receipt_hash: [u8; 32],
    pub publisher_name: String,
    pub description: String,
}

/// The manifest required bits in its own words, in the order the table
/// lists them.
pub fn capabilities(required: u64) -> Vec<String> {
    let held = |bits: u64| bits != 0 && required & bits == bits;
    WORDS.iter().filter(|(_, b)| held(*b)).map(|(w, _)| String::from(*w)).collect()
}

/// The parts of what `nonos dev build` left.
pub fn parts(b: &Built<'_>) -> Parts {
    Parts {
        name: b.manifest.name.clone(),
        manifest_hash: *blake3::hash(b.manifest_bytes).as_bytes(),
        package_hash: *blake3::hash(b.program).as_bytes(),
        capabilities: capabilities(b.manifest.required),
        recipe: b.recipe,
        tag_hash: *blake3::hash(b.tag).as_bytes(),
        trailer_hash: *blake3::hash(b.trailer).as_bytes(),
        root: b.root,
        receipt_hash: *blake3::hash(b.receipt).as_bytes(),
        publisher_name: String::from(b.publisher_name),
        description: String::from(b.description),
    }
}

fn printable(text: &str) -> bool {
    text.len() <= TEXT_MAX && text.bytes().all(|c| (0x20..0x7f).contains(&c))
}

/// Whether the parts could have come from a build here: a name a manifest
/// may carry, phrases of the table in its order with none twice, plain
/// printable text within its bound, and a trailer, root and receipt. The key holder
/// does not see the program, so it cannot fold the trailer; the market,
/// which has the package hash and the phrases, checks the root it names.
pub fn plausible(p: &Parts) -> bool {
    let name_ok = (1..=NAME_MAX).contains(&p.name.len())
        && p.name.bytes().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-');
    let mut at = 0;
    let words_ok = p.capabilities.iter().all(|w| {
        match WORDS.iter().skip(at).position(|(t, _)| *t == w.as_str()) {
            Some(i) => {
                at += i + 1;
                true
            }
            None => false,
        }
    });
    let proved = [p.trailer_hash, p.root, p.receipt_hash].iter().all(|h| *h != [0; 32]);
    name_ok && words_ok && proved && printable(&p.publisher_name) && printable(&p.description)
}
