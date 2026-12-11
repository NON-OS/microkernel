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

//! Check the witnessed paths and tag before building a proof.

use stark_proofs::crypto::stark::air::RATE;
use stark_proofs::crypto::stark::field::Fp;

use crate::domain::{KIND_BOOTLOADER, KIND_KERNEL};
use crate::native::{commit, leaf, tag};
use crate::params::{hasher, BOOT_DEPTH, KERNEL_DEPTH};
use crate::statement::Statement;
use crate::witness::{Path, Slot, Witness};

use super::Error;

fn fold(start: [Fp; RATE], path: &Path) -> [Fp; RATE] {
    let h = hasher();
    path.siblings.iter().zip(&path.right).fold(start, |node, (sib, &right)| {
        let (l, r) = if right { (sib, &node) } else { (&node, sib) };
        h.compress(l, r)
    })
}

/// The root an enrolled slot folds to: its leaf at the slot its path opens.
fn slot_root(kind: u64, s: &Slot, depth: usize) -> Result<[Fp; RATE], Error> {
    if s.path.siblings.len() != depth {
        return Err(Error::Shape);
    }
    let slot = s.path.slot().ok_or(Error::Shape)?;
    Ok(fold(leaf(kind, &s.digest, slot), &s.path))
}

/// The statement, checked directly before anything is proven. A false statement
/// is refused here with a reason rather than handed to the prover.
pub(super) fn check(st: &Statement, w: &Witness) -> Result<(), Error> {
    if slot_root(KIND_BOOTLOADER, &w.bootloader, BOOT_DEPTH)? != st.boot_root {
        return Err(Error::Witness("the bootloader is not a slot of B"));
    }
    if slot_root(KIND_KERNEL, &w.kernel, KERNEL_DEPTH)? != st.kernel_root {
        return Err(Error::Witness("the kernel is not a slot of P"));
    }
    if fold(commit(&w.secret), &w.device) != st.device_root {
        return Err(Error::Witness("the device is not enrolled in R"));
    }
    if tag(&w.secret, &st.scope) != st.tag {
        return Err(Error::Witness("the tag differs from the tag for this device and scope"));
    }
    Ok(())
}

#[cfg(test)]
pub(crate) fn check_for_test(st: &Statement, w: &Witness) -> Result<(), Error> {
    check(st, w)
}
