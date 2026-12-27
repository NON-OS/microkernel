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

//! The two slots of this boot, from what the loader left: the loader as the
//! kernel check of it admitted it, with the trailer of the loader; and this
//! kernel image measured by the loader. The kernel derives its slot once.

use nonos_attest_path::{Kind, MAGIC_V5};
use nonos_boot_measure::gate::{BOOT_EPOCH, DEPTH};
use spin::Once;

use super::footer::regions;
use super::record::{encode, RECORD_LEN};
use super::served::Trailer;
use super::slot::{slot, Slot};
use crate::boot::handoff::api::get_handoff;
use crate::boot::handoff::types::MODULE_KIND_BOOT_TRAILER;
use crate::security::boot::loader_check::{verdict, Verdict};
use crate::security::boot::modules::module_bytes;
use crate::syscall::microkernel::install_source::KIND_KERNEL_IMAGE;

/// Longer than any v4 trailer, whose proof is bounded by `MAX_PROOF_V4`.
const MAX_TRAILER: u64 = 4 * 1024 * 1024;
/// Longer than any signed kernel file this loader boots.
const MAX_KERNEL_FILE: u64 = 256 * 1024 * 1024;

static KERNEL: Once<Option<Slot>> = Once::new();

/// The record, or `None` when the loader was not admitted by the kernel
/// check or either image carries no trailer of its kind.
pub fn boot_slots_record() -> Option<[u8; RECORD_LEN]> {
    let loader = loader_slot()?;
    let kernel = (*KERNEL.call_once(kernel_slot))?;
    Some(encode(&loader, &kernel))
}

fn loader_slot() -> Option<Slot> {
    let admitted = match verdict()? {
        Verdict::Measured(a) | Verdict::SelfReported(a) => a,
        Verdict::Refused(_) | Verdict::NoEvidence => return None,
    };
    let trailer = module_bytes(MODULE_KIND_BOOT_TRAILER, MAX_TRAILER)?;
    let s = slot(Kind::Bootloader, &admitted.measurement, trailer)?;
    /* The root the check admitted the loader under, or no slot at all. */
    (blake3::Hash::from_bytes(s.root) == admitted.root).then_some(s)
}

fn kernel_slot() -> Option<Slot> {
    let file = module_bytes(KIND_KERNEL_IMAGE, MAX_KERNEL_FILE)?;
    let r = regions(file)?;
    let s = slot(Kind::Kernel, blake3::hash(r.kernel).as_bytes(), r.proof)?;
    if s.path.starts_with(&MAGIC_V5) {
        let policy = &get_handoff()?.policy;
        let checked = policy.checked == 1
            && policy.boot_epoch == BOOT_EPOCH
            && usize::from(policy.depth) == DEPTH
            && blake3::Hash::from_bytes(s.root) == policy.kernel_root;
        return checked.then_some(s);
    }
    Some(s)
}

/// The bytes of this boot's trailer of `which`, as the loader left them: the
/// kernel's cut from its signed file, the loader's its own module.
pub fn trailer(which: Trailer) -> Option<&'static [u8]> {
    match which {
        Trailer::Kernel => Some(regions(module_bytes(KIND_KERNEL_IMAGE, MAX_KERNEL_FILE)?)?.proof),
        Trailer::Loader => module_bytes(MODULE_KIND_BOOT_TRAILER, MAX_TRAILER),
    }
}
