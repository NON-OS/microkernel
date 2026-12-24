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

//! IRQ binding and notification. Cap requirement: `Irq`. Three flag
//! values are accepted today:
//!
//!   * `0`: legacy INTx. `irq_source` is the GSI of the device as
//!     reported by `mk_device_list`; `vector_count` must be 0.
//!   * `MK_IRQ_BIND_MSIX`: MSI-X. `irq_source` must be 0;
//!     `vector_count` is the run of table entries, 1..=64. The kernel
//!     gives the run N = min(vector_count, `MK_IRQ_MSIX_CLAIM_MAX`)
//!     vectors, programs the device MSI-X table, and returns the BASE
//!     grant id and BASE vector. Table entry `i` is served by grant
//!     `grant_id + i % N` at vector `vector + i % N`.
//!   * `MK_IRQ_BIND_MSI`: MSI, one vector. `irq_source` must be 0 and
//!     `vector_count` 1. For functions with MSI and no MSI-X; the
//!     kernel refuses it on a device that already holds MSI-X.

use super::types::{IrqBindOut, IrqPollOut};
use crate::syscall::{call_raw, N_MK_IRQ_ACK, N_MK_IRQ_BIND, N_MK_IRQ_POLL, N_MK_IRQ_UNBIND};

pub const MK_IRQ_BIND_MSIX: u32 = 1 << 0;
pub const MK_IRQ_BIND_MSI: u32 = 1 << 1;
/// The most MSI-X vectors one bind is given; further entries share them.
pub const MK_IRQ_MSIX_CLAIM_MAX: u32 = 16;

#[no_mangle]
pub extern "C" fn mk_irq_bind(
    device_id: u64,
    claim_epoch: u64,
    irq_source: u32,
    flags: u32,
    vector_count: u32,
    out: *mut IrqBindOut,
) -> i64 {
    // SAFETY: the pointers are those of the caller, passed on as given; this wrapper is
    // not yet unsafe (holes.md H-57). The kernel checks each against this
    // the mappings of the process: a wrong one fails or reaches only this process.
    unsafe {
        call_raw(
            N_MK_IRQ_BIND,
            [
                device_id,
                claim_epoch,
                irq_source as u64,
                flags as u64,
                vector_count as u64,
                out as u64,
            ],
        )
    }
}

#[no_mangle]
pub extern "C" fn mk_irq_unbind(grant_id: u64) -> i64 {
    // SAFETY: any pointer passed is from the borrowed slices of this function or
    // references, live and as long as the length beside it for the call.
    unsafe { call_raw(N_MK_IRQ_UNBIND, [grant_id, 0, 0, 0, 0, 0]) }
}

#[no_mangle]
pub extern "C" fn mk_irq_ack(grant_id: u64) -> i64 {
    // SAFETY: any pointer passed is from the borrowed slices of this function or
    // references, live and as long as the length beside it for the call.
    unsafe { call_raw(N_MK_IRQ_ACK, [grant_id, 0, 0, 0, 0, 0]) }
}

#[no_mangle]
pub extern "C" fn mk_irq_poll(grant_id: u64, out: *mut IrqPollOut) -> i64 {
    // SAFETY: the pointers are those of the caller, passed on as given; this wrapper is
    // not yet unsafe (holes.md H-57). The kernel checks each against this
    // the mappings of the process: a wrong one fails or reaches only this process.
    unsafe { call_raw(N_MK_IRQ_POLL, [grant_id, out as u64, 0, 0, 0, 0]) }
}
