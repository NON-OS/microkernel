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

//! Whether the family's packs hold a name at all, answered at once: the
//! hashes of every name they hold, and of the directories above each, made
//! once when they load. A toolkit asks for a great many names no pack has,
//! an icon in every size and context of a theme, and each had cost three
//! searches in every pack. Only "no pack has it" is answered here; a name
//! whose hash is held is looked up in the packs as before, so two names that
//! share a hash cost only the full look.

use alloc::vec::Vec;
use core::cell::RefCell;
use core::sync::atomic::Ordering::Relaxed;

use super::table::{Loaded, LOADS};

/// The table load the hashes are of, and the hashes: None when an entry
/// would not read, so nothing is answered from them.
struct Names(RefCell<Option<(u64, Option<Vec<u64>>)>>);
// SAFETY: the serve loop is the only thread that reads a guest's files.
unsafe impl Sync for Names {}

static NAMES: Names = Names(RefCell::new(None));

/// True only when no pack holds `name`, nor anything below it.
pub fn absent(packs: &[Loaded], name: &[u8]) -> bool {
    if name.is_empty() {
        return false;
    }
    let (mut held, load) = (NAMES.0.borrow_mut(), LOADS.load(Relaxed));
    if held.as_ref().map_or(true, |(of, _)| *of != load) {
        *held = Some((load, hashes(packs)));
    }
    let hashes = held.as_ref().and_then(|(_, h)| h.as_ref());
    hashes.is_some_and(|h| h.binary_search(&hash(name)).is_err())
}

fn hashes(packs: &[Loaded]) -> Option<Vec<u64>> {
    let mut all = Vec::new();
    for p in packs {
        for i in 0..p.index.len() {
            let name = p.index.entry(i).ok()?.name;
            all.push(hash(name));
            let dirs = name.iter().enumerate().filter(|(_, &b)| b == b'/');
            all.extend(dirs.map(|(at, _)| hash(&name[..at])));
        }
    }
    all.sort_unstable();
    all.dedup();
    Some(all)
}

/// FNV-1a, 64 bits: a name's place, not a secret.
fn hash(name: &[u8]) -> u64 {
    name.iter()
        .fold(0xcbf2_9ce4_8422_2325, |h, &b| (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3))
}
