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

//! The rule of operation 16 (ADR 0003): which receipt a development kernel
//! quotes at publish. Pure over the copies the handler made, naming the
//! fold and the table of admissions through what it is handed, so each
//! refusal and the order of them is proved on the host (kernel_proofs).
//!
//! The kernel quotes a receipt of the one shape a build writes, its link 7
//! empty, whose program this boot admitted in the local form under a tag
//! for the caps the release root folds. It computes the head itself; no
//! value of the caller is bound.

use nonos_receipt::{build_shape, BuildValues, Chain, Receipt};

/// The longest receipt and trailer quoted: the sizes the Terminal reads.
pub const RECEIPT_MAX: usize = 65_536;
pub const TRAILER_MAX: usize = 4_096;

/// Why a receipt is not quoted, in the order the checks run.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PublishRefusal {
    /// Check 4: a length is zero or past its bound. EINVAL.
    Size,
    /// Check 5: the caps reach past the local ceiling. EPERM.
    Ceiling,
    /// Check 6: not NRC v1, bytes after link 7, or link 7 not empty. EINVAL.
    Frame,
    /// Check 7: not the receipt of a build of these four values. EINVAL.
    Shape,
    /// Check 8: the trailer does not fold at slot 0, epoch 1. EACCES.
    Fold,
    /// Check 9: this boot admitted no such program under such a tag. EACCES.
    NotAdmitted,
}

/// Checks 4 and 5, from the record alone, before either copy is made.
pub fn before_copy(
    receipt_len: usize,
    trailer_len: usize,
    caps: u64,
    ceiling: u64,
) -> Result<(), PublishRefusal> {
    if !(1..=RECEIPT_MAX).contains(&receipt_len) || !(1..=TRAILER_MAX).contains(&trailer_len) {
        return Err(PublishRefusal::Size);
    }
    if caps & !ceiling != 0 {
        return Err(PublishRefusal::Ceiling);
    }
    Ok(())
}

/// Checks 6 to 9 over the copies: the head L6 to quote, or the refusal.
/// `trailer_digest` is SHA-256 of the copied trailer; `folds` is the fold
/// of a release root at the app slot; `admitted` reads the boot table.
pub fn after_copy(
    receipt: &[u8],
    trailer_digest: [u8; 32],
    caps: u64,
    folds: impl FnOnce(&[u8; 32], u64) -> bool,
    admitted: impl FnOnce(&[u8; 32], u64) -> bool,
) -> Result<[u8; 32], PublishRefusal> {
    let r = Receipt::decode(receipt).map_err(|_| PublishRefusal::Frame)?;
    if !r.quote.document.is_empty() {
        return Err(PublishRefusal::Frame);
    }
    let v = BuildValues {
        elf_digest: r.build.elf_digest,
        tree_hash: r.build.tree_hash,
        recipe_digest: r.build.recipe_digest,
        trailer_digest,
    };
    if build_shape(&v).encode().ok().as_deref() != Some(receipt) {
        return Err(PublishRefusal::Shape);
    }
    if !folds(&v.elf_digest, caps) {
        return Err(PublishRefusal::Fold);
    }
    if !admitted(&v.elf_digest, caps) {
        return Err(PublishRefusal::NotAdmitted);
    }
    Ok(Chain::decode(receipt).map_err(|_| PublishRefusal::Frame)?.head())
}
