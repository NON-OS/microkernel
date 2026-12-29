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

//! The order a pack goes in and out in, with the store reached through a
//! `Shelf` so the order is proved on the host (capsule_linux_proofs). A
//! pack a run holds open is neither replaced nor removed: the store answers
//! busy, and nothing of the package changes until the run is done.
//!
//! Every state a crash can leave serves no file that is not the package's:
//! the old pack with its trailer; no pack; the new pack under the old
//! trailer, which does not verify and so serves nothing; or the new pack
//! with its own trailer. A `.new` left over is no pack's name, so nothing
//! loads it, and the next put writes over it.

use alloc::vec::Vec;

use super::paths::trailer_of;
use super::shelf::{Held, Shelf, Unlinked, Wrote};

/// Where the pack at `at` is written whole before it takes the old one's place.
pub fn new_path(at: &[u8]) -> Vec<u8> {
    [at, b".new"].concat()
}

/// `pack` in at `at`, the name paths.rs gives a family's package, `trailer`
/// the one minted over its index.
pub fn swap(s: &mut impl Shelf, at: &[u8], pack: &[u8], trailer: &[u8]) -> Result<(), Held> {
    let new = new_path(at);
    let old = match s.write(&new, pack) {
        Wrote::Done => gone(s, at),
        refused => Err(held(refused)),
    };
    if let Err(why) = old {
        s.unlink(&new);
        return Err(why);
    }
    if !s.rename(&new, at) {
        return Err(Held::Unwritten);
    }
    match s.write(&trailer_of(at), trailer) {
        Wrote::Done => Ok(()),
        refused => Err(held(refused)),
    }
}

/// A write the store did not do, as the swap says it.
fn held(w: Wrote) -> Held {
    match w {
        Wrote::Full => Held::Full,
        Wrote::Done | Wrote::Failed => Held::Unwritten,
    }
}

/// A package laid down in several packs taken out: the record that names
/// its parts first, so not one part is served from the first step on, then
/// each part. A crash or a held part part way leaves no record, and a part
/// with no record loads nothing (parted.rs).
pub fn take_all(s: &mut impl Shelf, record: &[u8], parts: &[Vec<u8>]) -> Result<(), Held> {
    take(s, record)?;
    parts.iter().try_for_each(|p| take(s, p))
}

/// The pack at `at` out, then its trailer and any `.new` a crash left.
pub fn take(s: &mut impl Shelf, at: &[u8]) -> Result<(), Held> {
    gone(s, at)?;
    s.unlink(&trailer_of(at));
    s.unlink(&new_path(at));
    Ok(())
}

fn gone(s: &mut impl Shelf, at: &[u8]) -> Result<(), Held> {
    match s.unlink(at) {
        Unlinked::Gone => Ok(()),
        Unlinked::Busy => Err(Held::InUse),
        Unlinked::Failed => Err(Held::Unwritten),
    }
}
