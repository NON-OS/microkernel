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

//! A FAT volume read through for damage (crate::check): from the root,
//! every directory once and every chain to its end, each cluster claimed
//! once. A subdirectory that names its own first cluster, one of the
//! folders it is in, or the root is a folder inside itself.

use alloc::vec::Vec;

use super::boot::Root;
use super::dir::entries;
use super::table::{link, Link};
use super::volume::Fat;
use crate::check::{health, Claims, Damage, Health, Stop};
use crate::Sectors;

impl<S: Sectors> Fat<S> {
    /// What the volume is found to be. Reads only.
    pub fn health(&mut self) -> Health {
        let Some(mut claims) = Claims::new(self.geo.clusters) else { return Health::Unchecked };
        health(walk(self, &mut claims))
    }
}

/// Claim the chain at `first` to its end; how many clusters it holds.
fn claim_chain<S: Sectors>(fat: &mut Fat<S>, c: &mut Claims, first: u32) -> Result<u64, Stop> {
    let mut at = first;
    let mut n = 0u64;
    loop {
        c.claim(at)?;
        n += 1;
        match link(fat, at)? {
            Link::Next(next) => at = next,
            Link::End => return Ok(n),
            Link::Free => return Err(Damage::Broken("a chain into a free cluster").into()),
            Link::Bad => return Err(Damage::Broken("a chain into a bad cluster").into()),
        }
    }
}

fn walk<S: Sectors>(fat: &mut Fat<S>, c: &mut Claims) -> Result<(), Stop> {
    let root = match fat.geo.root {
        Root::Fixed { .. } => 0,
        Root::Chain(first) => {
            claim_chain(fat, c, first)?;
            first
        }
    };
    let cl = fat.geo.cluster_bytes as u64;
    // Each directory to read, with the folders it is in.
    let mut todo: Vec<(u32, Vec<u32>)> = Vec::from([(0, Vec::new())]);
    while let Some((dir, mut above)) = todo.pop() {
        let listed = entries(fat, dir)?;
        above.push(if dir == 0 { root } else { dir });
        for e in listed {
            c.entry()?;
            if e.dir {
                if e.first == 0 || above.contains(&e.first) {
                    return Err(Damage::FolderLoop.into());
                }
                claim_chain(fat, c, e.first)?;
                todo.push((e.first, above.clone()));
            } else if e.first != 0 {
                if claim_chain(fat, c, e.first)? * cl < e.size as u64 {
                    return Err(Damage::Broken("a chain shorter than its file").into());
                }
            } else if e.size != 0 {
                return Err(Damage::Broken("a file with bytes and no cluster").into());
            }
        }
    }
    Ok(())
}
