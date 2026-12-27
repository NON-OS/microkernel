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

//! The proof trailers of this boot as the kernel serves them to a holder of
//! AttestRead (`MkBootFacts` selectors 1 and 2), and the statement each
//! proves, built from the records the board already reads: the kernel's root
//! (`MkAttestPolicy`) and the hash the loader took of the kernel
//! (`MkAttestStatus`); the loader's root and measurement as the kernel found
//! them (`MkBootAttest`). A loader the kernel did not measure is not checked.

use alloc::vec;
use alloc::vec::Vec;

use nonos_boot_check::statement::{format_of, proof_of};
use nonos_boot_check::Slot;
use nonos_libc::boot_facts::{
    mk_boot_trailer, mk_boot_trailer_len, BOOT_TRAILER_KERNEL, BOOT_TRAILER_LOADER,
};

use crate::about::data::proofs::judge::facts::{Facts, Loader};
use crate::about::data::proofs::live::{Inputs, Missing};

/// Longer than any trailer: a path and one proof.
const MOST: i64 = 1 << 20;

fn served(selector: u64, slot: Slot) -> Result<Vec<u8>, Missing> {
    let n = mk_boot_trailer_len(selector);
    if n <= 0 || n > MOST {
        return Err(Missing::Served(slot, n.min(0)));
    }
    let mut out = vec![0u8; n as usize];
    match mk_boot_trailer(selector, &mut out) {
        got if got == n => Ok(out),
        got => Err(Missing::Served(slot, got.min(0))),
    }
}

pub fn live_inputs(f: &Facts) -> Result<Vec<Inputs>, Missing> {
    let root = f.trees.and_then(|t| t.kernel).map(|t| t.root);
    let root = root.ok_or(Missing::NoRoot(Slot::Kernel))?;
    let measurement = f.record.map(|r| r.kernel).ok_or(Missing::NoRoot(Slot::Kernel))?;
    let trailer = served(BOOT_TRAILER_KERNEL, Slot::Kernel)?;
    let mut all = vec![Inputs { slot: Slot::Kernel, root, measurement, trailer }];
    if let Some(Loader::Measured { measurement, tree }) = f.loader {
        let trailer = served(BOOT_TRAILER_LOADER, Slot::Loader)?;
        all.push(Inputs { slot: Slot::Loader, root: tree.root, measurement, trailer });
    }
    Ok(all)
}

/// The format the kernel's proof names, read from the trailer as served.
pub fn kernel_format() -> Option<u8> {
    let t = served(BOOT_TRAILER_KERNEL, Slot::Kernel).ok()?;
    proof_of(Slot::Kernel, &t).and_then(format_of)
}
