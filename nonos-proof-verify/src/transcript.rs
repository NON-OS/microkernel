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

//! Rebuild an enrolment root from transcript slots and the recorded pad seed.

mod fields;

pub use fields::hex32;
use fields::{number, once, set, slot};

use nonos_attest_path::{digest_to_bytes, Poseidon, Tree};

use crate::check::DEPTH;
use crate::measure::{Slot, BOOT_EPOCH, POLICY_EPOCH};

/// The existing transcript format, with native leaves for capsule trees.
pub const HEADER: &str = "nonos-policy-transcript v2";
/// The transcript format for native leaves of every admitted kind.
pub const NATIVE_HEADER: &str = "nonos-policy-transcript v3";
const LEAVES: usize = 1 << DEPTH;

/// A transcript whose recorded root its slots reproduce.
#[derive(Debug)]
pub struct Transcript {
    pub slots: Vec<Slot>,
    pub root: [u8; 32],
    #[cfg(feature = "release-roots")]
    pub(crate) native_only: bool,
}

/// Read `text` and rebuild its root. Refused: another header, a depth or epoch
/// the gates do not use, a slot out of order or malformed, a key given twice
/// or missing, an unknown line, or a recorded root the slots do not give.
pub fn read(text: &str) -> Result<Transcript, String> {
    let mut lines = text.lines();
    let native_only = match lines.next() {
        Some(HEADER) => false,
        Some(NATIVE_HEADER) => true,
        _ => return Err(format!("not a policy transcript (want {HEADER:?} or {NATIVE_HEADER:?})")),
    };
    let mut slots = Vec::new();
    let (mut seed, mut recorded) = (None, None);
    let (mut depth, mut policy, mut boot) = (false, false, false);
    for (n, line) in lines.enumerate() {
        let at = n + 2;
        let f: Vec<&str> = line.split_whitespace().collect();
        match f.as_slice() {
            [] => {}
            ["tool", ..] | ["source", ..] => {}
            ["depth", d] => once(&mut depth, at, "depth", number(d) == Some(DEPTH as u64))?,
            ["policy_epoch", e] => {
                once(&mut policy, at, "policy_epoch", number(e) == Some(POLICY_EPOCH))?
            }
            ["boot_epoch", e] => once(&mut boot, at, "boot_epoch", number(e) == Some(BOOT_EPOCH))?,
            ["pad_seed", p] => set(&mut seed, at, "pad_seed", hex32(p))?,
            ["root", r] => set(&mut recorded, at, "root", hex32(r))?,
            ["slot", i, rest @ ..] => {
                if recorded.is_some() {
                    return Err(format!("line {at}: a slot after the root"));
                }
                if number(i) != Some(slots.len() as u64) {
                    return Err(format!("line {at}: slot {i} out of order"));
                }
                slots.push(slot(rest).ok_or_else(|| format!("line {at}: malformed slot"))?);
            }
            _ => return Err(format!("line {at}: not a transcript line")),
        }
    }
    if !(depth && policy && boot) {
        return Err("the depth or an epoch is not recorded".into());
    }
    let seed = seed.ok_or("no pad seed recorded")?;
    let recorded = recorded.ok_or("no root recorded")?;
    let root = root_of(&slots, &seed, native_only)?;
    if root != recorded {
        return Err(format!(
            "the transcript records root {} but its slots give {}",
            crate::hex(&recorded),
            crate::hex(&root)
        ));
    }
    Ok(Transcript {
        slots,
        root,
        #[cfg(feature = "release-roots")]
        native_only,
    })
}

/// The root of `slots` padded with `seed`, as the enroll tool commits it.
pub fn rebuild(slots: &[Slot], seed: &[u8; 32]) -> Result<[u8; 32], String> {
    root_of(slots, seed, false)
}

fn root_of(slots: &[Slot], seed: &[u8; 32], native_only: bool) -> Result<[u8; 32], String> {
    if slots.is_empty() || slots.len() > LEAVES {
        return Err(format!("{} slots, want 1 to {LEAVES}", slots.len()));
    }
    let h = Poseidon::new();
    let leaves = crate::leaves::of(&h, slots, seed, LEAVES, native_only)?;
    let tree = Tree::commit(&h, &leaves, DEPTH).ok_or("the tree does not commit")?;
    Ok(digest_to_bytes(&tree.root().ok_or("the tree has no root")?))
}
