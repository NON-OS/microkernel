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

//! The requester ids the DMA of a device may carry besides its own, pure.
//! A bridge to conventional PCI forwards what it takes from below under an
//! id of its own, so the IOMMU sees that id; each one on the way up adds
//! one. Every alias joins the domain of the device, or its DMA is denied, or
//! worse, lands in whatever domain holds the alias. kernel_proofs::acs_group.

extern crate alloc;

use alloc::vec::Vec;

use super::acs_tree::{Bdf, Func};

/// Bridges deeper than this are taken for a loop.
const MAX_HOPS: usize = 32;

/// Each alias of `at`, nearest first, without repeats.
pub(crate) fn aliases(at: Bdf, all: &[Func]) -> Vec<Bdf> {
    let mut found: Vec<Bdf> = Vec::new();
    let mut below = at;
    // Indexed loops and a flag in place of `break`; the iterator forms and an
    // exit from the middle are outside the fragment the extraction translates.
    let mut hops = 0;
    let mut top = false;
    while !top && hops < MAX_HOPS {
        match bridge_over(all, below.0) {
            None => top = true,
            Some(bridge) => {
                if let Some(alias) = bridge.alias {
                    if alias != at && !holds(&found, alias) {
                        found.push(alias);
                    }
                }
                below = bridge.at;
            }
        }
        hops += 1;
    }
    found
}

/// The first function whose secondary bus is `bus`.
fn bridge_over(all: &[Func], bus: u8) -> Option<Func> {
    let mut hit = None;
    let mut i = 0;
    while i < all.len() {
        let f = all[i];
        let under = match f.buses {
            Some((s, _)) => s == bus,
            None => false,
        };
        if hit.is_none() && under {
            hit = Some(f);
        }
        i += 1;
    }
    hit
}

fn holds(found: &[Bdf], b: Bdf) -> bool {
    let mut yes = false;
    let mut i = 0;
    while i < found.len() {
        yes = yes || found[i] == b;
        i += 1;
    }
    yes
}
