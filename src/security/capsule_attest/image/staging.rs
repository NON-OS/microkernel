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
//! The image of a load staged in frames (ADR 0004, checks page, steps 9 and
//! 10): the digest taken a unit at a time as each lies in the run once
//! written, tied to that run by its address and length, and the image made
//! only from the run it was taken over, hashed whole and in order.

use super::MeasuredImage;

/// The digest of an image staged into a run a unit at a time: the hasher,
/// the bytes hashed from the start of the run, and the address and length
/// of the run, fixed by the first unit.
pub struct Staging {
    hasher: blake3::Hasher,
    hashed: usize,
    run: Option<(usize, usize)>,
}

impl Default for Staging {
    fn default() -> Self {
        Self { hasher: blake3::Hasher::new(), hashed: 0, run: None }
    }
}

impl Staging {
    /// Hash `run[hashed..to]`, the next unit as it lies in the run now;
    /// false, nothing hashed, for a range that is not the next one or a run
    /// other than the one the first unit was hashed in.
    pub fn hash_to(&mut self, run: &[u8], to: usize) -> bool {
        let named = (run.as_ptr().addr(), run.len());
        if self.run.is_some_and(|r| r != named) {
            return false;
        }
        let Some(unit) = run.get(self.hashed..to) else { return false };
        self.hasher.update(unit);
        self.hashed = to;
        self.run = Some(named);
        true
    }
}

impl<'a> MeasuredImage<'a> {
    /// The image staged in `run` (step 10): `None` unless `staging` hashed
    /// this very run, every byte of it, in order, as it lay there.
    #[must_use]
    pub fn staged(run: &'a [u8], staging: Staging) -> Option<Self> {
        let Staging { hasher, hashed, run: over } = staging;
        let whole = over == Some((run.as_ptr().addr(), run.len()));
        (whole && hashed == run.len())
            .then(|| Self { bytes: run, digest: *hasher.finalize().as_bytes() })
    }
}
