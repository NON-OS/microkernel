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

//! The enrolled set is the shipped set. Every capsule trailer verifying is not
//! enough: a tree enrolled for an older set still holds the slots of capsules
//! that no longer ship, with no trailer or manifest committed for them. The
//! seal reads the transcript beside the root and refuses any slot no shipped
//! capsule fills, and any shipped capsule no slot holds.

use nonos_proof_verify::{read_transcript, Slot};

use crate::io::{die, hex, read};

/// A capsule as a slot holds it: its BLAKE3 and its capability word.
pub type Shipped = ([u8; 32], u64);

/// The slots no shipped capsule fills, by index, and the shipped capsules no
/// slot holds. Each slot fills at most one shipped capsule.
pub fn differ(slots: &[Slot], shipped: &[Shipped]) -> (Vec<usize>, Vec<Shipped>) {
    let mut left: Vec<Shipped> = shipped.to_vec();
    let mut stale = Vec::new();
    for (i, s) in slots.iter().enumerate() {
        let at = match s {
            Slot::Capsule(h, c) => left.iter().position(|x| x == &(*h, *c)),
            _ => None,
        };
        match at {
            Some(j) => drop(left.swap_remove(j)),
            None => stale.push(i),
        }
    }
    (stale, left)
}

/// The transcript text against `root` and the shipped set: the slot count,
/// or why the enrolled set is not the shipped set.
pub fn check(text: &str, root: &[u8; 32], shipped: &[Shipped]) -> Result<usize, String> {
    let tr = read_transcript(text)?;
    if &tr.root != root {
        return Err(format!("the transcript is for root {}, not {}", hex(&tr.root), hex(root)));
    }
    let (stale, missing) = differ(&tr.slots, shipped);
    if stale.is_empty() && missing.is_empty() {
        return Ok(tr.slots.len());
    }
    let mut why = format!(
        "the enrolled set is not the shipped set: {} stale slots, {} capsules without a slot",
        stale.len(),
        missing.len()
    );
    for i in &stale {
        why +=
            &format!("\n  slot {i} holds no shipped capsule: no trailer or manifest ships for it");
    }
    for (h, c) in &missing {
        why += &format!("\n  capsule {} caps {c:#x} holds no slot", hex(h));
    }
    Err(why)
}

/// Die unless the transcript beside `root_path` reproduces that root and its
/// slots are exactly `shipped`.
pub fn require(root_path: &str, root: &[u8; 32], shipped: &[Shipped]) {
    let file = format!("{root_path}.transcript");
    let text =
        String::from_utf8(read(&file)).unwrap_or_else(|_| die(&format!("{file} is not text")));
    match check(&text, root, shipped) {
        Ok(n) => println!("the {n} enrolled slots are exactly the shipped capsules"),
        Err(e) => die(&format!("{file}: {e}")),
    }
}

#[cfg(test)]
#[path = "exact_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "exact_seal_tests.rs"]
mod seal_tests;
