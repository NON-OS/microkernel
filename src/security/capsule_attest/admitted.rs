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

//! `Admitted`: the verdict of a cert-less start, the tag of this machine, a
//! release root or the admission of a copy, made only from the image the
//! check read.

use super::image::MeasuredImage;
use crate::security::attest_registry::{attested_of, AttestedCapsule};
use crate::security::dev_roots::Authority;

/// What admitted an image with no certificate: its measurement and the
/// authority whose word it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Admitted {
    measurement: [u8; 32],
    authority: Authority,
}

impl Admitted {
    /*
     * The measurement is the digest of the image the check read, never a
     * digest a caller names, so a verdict cannot be carried to other bytes:
     * the start maps an image only for a verdict of its digest.
     */
    pub(in crate::security) fn of(image: &MeasuredImage<'_>, authority: Authority) -> Self {
        Self { measurement: *image.digest(), authority }
    }

    /*
     * A copy runs under the word that proved its parent. The record is read
     * here, once, from the registry, never handed in, and returned for the
     * copy rule; the verdict is made only when that record is of this
     * image: a parent attested under other bytes admits nothing.
     */
    pub(crate) fn of_parent(
        image: &MeasuredImage<'_>,
        parent_pid: u32,
    ) -> Option<(AttestedCapsule, Option<Self>)> {
        let parent = attested_of(parent_pid)?;
        let verdict =
            (parent.measurement == *image.digest()).then(|| Self::of(image, parent.authority));
        Some((parent, verdict))
    }

    /// The measurement of the image this verdict admitted.
    #[must_use]
    pub fn measurement(&self) -> &[u8; 32] {
        &self.measurement
    }

    /// Whose word admitted it.
    #[must_use]
    pub fn authority(&self) -> Authority {
        self.authority
    }
}
