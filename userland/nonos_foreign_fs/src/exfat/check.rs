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

//! An exFAT volume read through for damage (crate::check): from the root,
//! every directory once and every stream's clusters, each claimed once: a
//! run from its first cluster when its entry keeps no chain, else the
//! allocation table to its end. A subdirectory that names the root, its
//! own first cluster or one of the folders it is in is a folder inside
//! itself.

use alloc::vec::Vec;

use super::dir::list;
use super::entry::Entry;
use super::path::root;
use super::volume::ExFat;
use crate::check::{health, Claims, Damage, Health, Stop};
use crate::Sectors;

const END: u32 = 0xFFFF_FFFF;
const BAD: u32 = 0xFFFF_FFF7;

impl<S: Sectors> ExFat<S> {
    /// What the volume is found to be. Reads only.
    pub fn health(&mut self) -> Health {
        let Some(mut claims) = Claims::new(self.geo.clusters) else { return Health::Unchecked };
        health(walk(self, &mut claims))
    }
}

/// Claim the chain at `first` to its end; how many clusters it holds.
fn claim_chain<S: Sectors>(v: &mut ExFat<S>, c: &mut Claims, first: u32) -> Result<u64, Stop> {
    let mut at = first;
    let mut n = 0u64;
    loop {
        c.claim(at)?;
        n += 1;
        let mut b = [0u8; 4];
        v.table_bytes(v.geo.fat_offset + at as u64 * 4, &mut b)?;
        match u32::from_le_bytes(b) {
            END => return Ok(n),
            BAD => return Err(Damage::Broken("a chain into a bad cluster").into()),
            next => at = next,
        }
    }
}

/// Claim the clusters of `e`'s stream.
fn claim_stream<S: Sectors>(v: &mut ExFat<S>, c: &mut Claims, e: &Entry) -> Result<(), Stop> {
    let cl = v.geo.cluster_bytes as u64;
    let want = e.size.div_ceil(cl);
    if want == 0 {
        return Ok(());
    }
    if e.contiguous {
        let last = e.first as u64 + want - 1;
        if last > u32::MAX as u64 {
            return Err(Damage::Broken("a run past the cluster heap").into());
        }
        for n in e.first..=last as u32 {
            c.claim(n)?;
        }
        return Ok(());
    }
    if claim_chain(v, c, e.first)? < want {
        return Err(Damage::Broken("a chain shorter than its stream").into());
    }
    Ok(())
}

fn walk<S: Sectors>(v: &mut ExFat<S>, c: &mut Claims) -> Result<(), Stop> {
    let top = v.geo.root;
    claim_chain(v, c, top)?;
    let mut todo: Vec<(Entry, Vec<u32>)> = Vec::from([(root(), Vec::new())]);
    while let Some((dir, mut above)) = todo.pop() {
        let listed = list(v, &dir)?;
        above.push(if dir.first == 0 { top } else { dir.first });
        for e in listed {
            c.entry()?;
            if e.dir && (e.first == 0 || above.contains(&e.first)) {
                return Err(Damage::FolderLoop.into());
            }
            claim_stream(v, c, &e)?;
            if e.dir {
                todo.push((e, above.clone()));
            }
        }
    }
    Ok(())
}
