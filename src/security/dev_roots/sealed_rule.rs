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

//! The kept list of release roots, as bytes: its generation, then every root
//! with its pin, in a fixed layout of `MAX_RELEASE` entries, the unused ones
//! zero. Pure, naming
//! only release_rule.rs, so the layout is proved on the host; the seal over
//! it is the seal of the kernel (sealed.rs).
//!
//! Read whole or not at all: one entry out of shape refuses the list, so a
//! list is never partly trusted.

use super::release_rule::{Pin, APP_MAX, MAX_RELEASE};

/// Names the layout, so a list of another shape is never read as this one.
pub const MAGIC: &[u8; 8] = b"NDEVREL1";
/// Root, caps and release (both little-endian), the name length, the name.
pub const ENTRY_LEN: usize = 32 + 8 + 8 + 1 + APP_MAX;
/// Where the entries start: after the magic, the generation (little-endian)
/// and the count.
const HEAD: usize = 8 + 8 + 1;
/// The head and every entry.
pub const BODY_LEN: usize = HEAD + MAX_RELEASE * ENTRY_LEN;

const NO_PIN: Pin = Pin { caps: 0, release: 0, app: [0; APP_MAX], app_len: 0 };

/// The roots of a list, `n` of them in order, and its generation.
pub struct Kept {
    pub generation: u64,
    pub roots: [([u8; 32], Pin); MAX_RELEASE],
    pub n: usize,
}

/// The generation a boot seals from once it restored a list of `kept`: never
/// below it, so a list sealed after a restore is always the later one.
pub fn after_restore(current: u64, kept: u64) -> u64 {
    if kept > current {
        kept
    } else {
        current
    }
}

/// `entries` laid out under `generation`, or None when there are more than
/// a release may hold.
pub fn encode(generation: u64, entries: &[([u8; 32], Pin)]) -> Option<[u8; BODY_LEN]> {
    if entries.len() > MAX_RELEASE {
        return None;
    }
    let mut out = [0u8; BODY_LEN];
    out[..8].copy_from_slice(MAGIC);
    out[8..16].copy_from_slice(&generation.to_le_bytes());
    out[16] = entries.len() as u8;
    for (i, (root, pin)) in entries.iter().enumerate() {
        let e = &mut out[HEAD + i * ENTRY_LEN..HEAD + (i + 1) * ENTRY_LEN];
        e[..32].copy_from_slice(root);
        e[32..40].copy_from_slice(&pin.caps.to_le_bytes());
        e[40..48].copy_from_slice(&pin.release.to_le_bytes());
        e[48] = pin.app_len;
        e[49..].copy_from_slice(&pin.app);
    }
    Some(out)
}

/// The roots `body` keeps, or None for any byte out of shape: the wrong
/// magic or length, a count past what a release may hold, an unused entry not zero, a zero
/// or repeated root, caps past `ceiling`, or a name `app_ok` refuses or
/// with bytes after its length.
pub fn decode(body: &[u8], ceiling: u64, app_ok: fn(&[u8]) -> bool) -> Option<Kept> {
    if body.len() != BODY_LEN || &body[..8] != MAGIC || body[16] as usize > MAX_RELEASE {
        return None;
    }
    let n = body[16] as usize;
    let mut generation = [0u8; 8];
    generation.copy_from_slice(&body[8..16]);
    let generation = u64::from_le_bytes(generation);
    let mut kept = Kept { generation, roots: [([0u8; 32], NO_PIN); MAX_RELEASE], n };
    for i in 0..MAX_RELEASE {
        let e = &body[HEAD + i * ENTRY_LEN..HEAD + (i + 1) * ENTRY_LEN];
        if i >= n {
            if e.iter().any(|&b| b != 0) {
                return None;
            }
            continue;
        }
        let mut root = [0u8; 32];
        root.copy_from_slice(&e[..32]);
        let (mut caps, mut release) = ([0u8; 8], [0u8; 8]);
        caps.copy_from_slice(&e[32..40]);
        release.copy_from_slice(&e[40..48]);
        let len = e[48] as usize;
        let mut pin = Pin {
            caps: u64::from_le_bytes(caps),
            release: u64::from_le_bytes(release),
            app: [0; APP_MAX],
            app_len: e[48],
        };
        pin.app.copy_from_slice(&e[49..]);
        let shaped = root != [0u8; 32]
            && pin.caps & !ceiling == 0
            && (1..=APP_MAX).contains(&len)
            && e[49 + len..].iter().all(|&b| b == 0)
            && app_ok(&e[49..49 + len])
            && kept.roots[..i].iter().all(|(r, _)| *r != root);
        if !shaped {
            return None;
        }
        kept.roots[i] = (root, pin);
    }
    Some(kept)
}
