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
//! The fields of a release the check reads. For an app built with
//! `nonos dev` (nonos_dev_listing): the package hash is BLAKE3-256 of the
//! program, which is the bare ELF of out/NAME; the trailer hash is
//! BLAKE3-256 of the v5 trailer of out/NAME.trailer; the proof anchors are
//! the recipe digest (0), BLAKE3-256 of the start tag (1), the developer
//! root (2) and BLAKE3-256 of the receipt of the build (3); and the
//! capabilities are the manifest phrases the program requires.

use alloc::string::String;

use nonos_dev::WORDS;

/// The anchor that names the developer root the trailer folds to.
pub const ANCHOR_ROOT: usize = 2;
/// The anchor that names the receipt of the build, by its BLAKE3-256.
pub const ANCHOR_RECEIPT: usize = 3;

/// The fields of one release, as the market serves them.
#[derive(Clone, Copy, Debug)]
pub struct Release<'a> {
    pub package_hash: [u8; 32],
    pub zk_trailer_hash: [u8; 32],
    pub proof_anchors: &'a [[u8; 32]],
    /// The required capabilities, in the phrases of the manifest table.
    pub capabilities: &'a [String],
    /// The publisher key of the listing: the key the index names for the
    /// entry and the publisher signature is verified under.
    pub publisher: [u8; 32],
}

impl Release<'_> {
    /// Anchor `at`, None when the release has none there or it is zero.
    pub fn anchor(&self, at: usize) -> Option<[u8; 32]> {
        self.proof_anchors.get(at).copied().filter(|a| *a != [0; 32])
    }
}

/// The capability word `phrases` stand for: phrases of the table, in its
/// order, none twice, as a build writes them (nonos_dev_listing). None for
/// any other list, so no phrase is ever dropped or read loosely.
pub fn caps_of(phrases: &[String]) -> Option<u64> {
    let mut at = 0;
    let mut caps = 0;
    for p in phrases {
        let (i, (_, bits)) = WORDS.iter().enumerate().skip(at).find(|(_, (w, _))| *w == p)?;
        caps |= bits;
        at = i + 1;
    }
    Some(caps)
}
