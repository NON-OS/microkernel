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

//! The bundles the kernel lists, read whole once. The kernel holds its
//! list for the boot, so an index names one bundle for the life of vfs.

use alloc::vec::Vec;

use nonos_toolchain_bundle::{Name, MAX_BUNDLES};

use super::calls::{list, Fault};
use super::shelf::note;

/// One bundle as the kernel answers for it; nothing here is read from the
/// disk but through the kernel, which takes each from its baked record.
pub(super) struct Listed {
    pub(super) name: Name,
    pub(super) root: [u8; 32],
    pub(super) body_len: u64,
}

pub(super) enum Asked {
    /// The bundles of this boot, none when no toolchain is served.
    Held(Vec<Listed>),
    /// No answer yet: no disk kept, or a read that failed.
    Later,
}

/// Every bundle the kernel lists, or none at all: a name repeated or out
/// of rule, or more bundles than a list holds, serves no toolchain.
pub(super) fn ask() -> Asked {
    let mut held: Vec<Listed> = Vec::new();
    for index in 0..=MAX_BUNDLES {
        let raw = match list(index) {
            Ok(raw) => raw,
            Err(Fault::Past) => return Asked::Held(held),
            Err(Fault::Denied) => return none("vfs holds no mark"),
            Err(Fault::Refused | Fault::Busy | Fault::Io) => return Asked::Later,
        };
        if index == MAX_BUNDLES {
            return none("more bundles than a list holds");
        }
        let Some(one) = listed(&raw) else { return none("an answer out of rule") };
        if held.iter().any(|h| h.name == one.name) {
            return none("a name listed twice");
        }
        held.push(one);
    }
    none("more bundles than a list holds")
}

fn none(why: &str) -> Asked {
    note("the list", why);
    Asked::Held(Vec::new())
}

/// The name field, NUL padded, the root and the body length of an answer.
fn listed(raw: &[u8; 72]) -> Option<Listed> {
    let (field, rest) = raw.split_at(32);
    let len = field.iter().position(|&b| b == 0).unwrap_or(field.len());
    let (text, pad) = field.split_at(len);
    if pad.iter().any(|&b| b != 0) {
        return None;
    }
    let name = core::str::from_utf8(text).ok().and_then(|t| Name::parse(t).ok())?;
    let (root, body) = rest.split_at(32);
    let root: [u8; 32] = root.try_into().ok()?;
    let body_len = u64::from_le_bytes(body.try_into().ok()?);
    Some(Listed { name, root, body_len })
}
