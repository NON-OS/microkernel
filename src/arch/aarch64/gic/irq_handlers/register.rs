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

//! Claiming and releasing an INTID handler slot for the kernel or a
//! capsule. A claim is a compare-exchange, so only one claimant wins a slot.

use core::sync::atomic::Ordering;

use super::super::intid::slot;
use super::state::{IRQ_HANDLERS, IRQ_OWNERS, OWNER_CAPSULE, OWNER_FREE, OWNER_KERNEL};

#[derive(Debug, Clone, Copy)]
pub enum GicIrqError {
    OutOfRange,
    AlreadyClaimed,
    NotOwner,
}

pub fn register(intid: u32, handler: fn(u32)) -> Result<(), GicIrqError> {
    claim(intid, handler, OWNER_KERNEL)
}

pub fn register_for_capsule(intid: u32, handler: fn(u32)) -> Result<(), GicIrqError> {
    claim(intid, handler, OWNER_CAPSULE)
}

pub fn unregister(intid: u32) -> Result<(), GicIrqError> {
    release(intid, OWNER_KERNEL)
}

pub fn unregister_for_capsule(intid: u32) -> Result<(), GicIrqError> {
    release(intid, OWNER_CAPSULE)
}

/// Whether the kernel holds `intid` with `handler`. An SGI or PPI is banked:
/// each CPU has its own, all served from one slot here, so the boot CPU
/// registers it once and a secondary only checks it is there before enabling
/// its own. Registering again would find the slot claimed.
pub fn holds_kernel_handler(intid: u32, handler: fn(u32)) -> bool {
    let Some(at) = slot(intid) else { return false };
    IRQ_OWNERS[at].load(Ordering::Acquire) == OWNER_KERNEL
        && IRQ_HANDLERS[at].load(Ordering::Acquire) == handler as *mut ()
}

/// Whether anyone holds `intid` with a handler in place.
pub fn is_handled(intid: u32) -> bool {
    slot(intid).is_some_and(|at| !IRQ_HANDLERS[at].load(Ordering::Acquire).is_null())
}

fn claim(intid: u32, handler: fn(u32), owner: u8) -> Result<(), GicIrqError> {
    let at = slot(intid).ok_or(GicIrqError::OutOfRange)?;
    IRQ_OWNERS[at]
        .compare_exchange(OWNER_FREE, owner, Ordering::AcqRel, Ordering::Acquire)
        .map_err(|_| GicIrqError::AlreadyClaimed)?;
    IRQ_HANDLERS[at].store(handler as *mut (), Ordering::Release);
    Ok(())
}

fn release(intid: u32, expected: u8) -> Result<(), GicIrqError> {
    let at = slot(intid).ok_or(GicIrqError::OutOfRange)?;
    if IRQ_OWNERS[at].load(Ordering::Acquire) != expected {
        return Err(GicIrqError::NotOwner);
    }
    IRQ_HANDLERS[at].store(core::ptr::null_mut(), Ordering::Release);
    IRQ_OWNERS[at].store(OWNER_FREE, Ordering::Release);
    Ok(())
}
