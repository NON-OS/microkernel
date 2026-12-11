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

//! Running commands on a unit and waiting for them: the commands, a
//! COMPLETION_WAIT behind them that stores to memory (48882, 2.4.1), the
//! tail, then the store polled, since commands complete in order.

use core::sync::atomic::{compiler_fence, Ordering};

use super::command::{command_opcode, completion_wait, Command};
use super::error::AmdViError;
use super::regs;
use super::ring::RINGS;
use super::units::units;
use crate::arch::x86_64::iommu::regs::offsets::COMMAND_MS;
use crate::arch::x86_64::iommu::tables::view::Frame;
use crate::arch::x86_64::iommu::unit::clock::wait_ms;

/// Returns once unit `index` stored the sequence of this batch, which it does
/// only after every command before the wait completed.
pub(super) fn submit(index: usize, batch: &[Command]) -> Result<(), AmdViError> {
    let unit = units().get(index).ok_or(AmdViError::NotPresent)?;
    let mut ring = RINGS.get(index).ok_or(AmdViError::NotPresent)?.lock();
    if ring.phys == 0 {
        return Err(AmdViError::NotPresent);
    }
    let head = regs::ring_index(unit.read64(regs::CMD_HEAD).ok_or(AmdViError::Timeout)?);
    let free = (head + regs::RING_ENTRIES - ring.tail - 1) % regs::RING_ENTRIES;
    if (free as usize) < batch.len() + 1 {
        return Err(AmdViError::Timeout);
    }
    ring.sequence = ring.sequence.wrapping_add(1).max(1);
    let sequence = ring.sequence;
    let wait = completion_wait(ring.store_phys, sequence);
    let slots = Frame::at(ring.phys).map_err(|_| AmdViError::TableUnreachable)?;
    let mut tail = ring.tail;
    for command in batch.iter().chain(core::iter::once(&wait)) {
        let at = tail as usize * 2;
        slots.write(at, ((command[1] as u64) << 32) | command[0] as u64)?;
        slots.write(at + 1, ((command[3] as u64) << 32) | command[2] as u64)?;
        tail = regs::ring_next(tail);
    }
    ring.tail = tail;
    compiler_fence(Ordering::SeqCst);
    // SAFETY: eKisNonos <ekisanon@proton.me> - every slot below the new tail holds a command
    // written above; the commands only invalidate caches.
    unsafe { unit.write64(regs::CMD_TAIL, regs::ring_offset(ring.tail)) };
    let store = Frame::at(ring.store_phys).map_err(|_| AmdViError::TableUnreachable)?;
    // The unit stores the sequence into the first quadword of the page.
    let done = wait_ms(COMMAND_MS, || store.read(0).is_ok_and(|word| word == sequence));
    if done {
        Ok(())
    } else {
        if let Some(first) = batch.first() {
            crate::log::warn!(
                "[amd-vi] command opcode {} did not complete in time",
                command_opcode(*first)
            );
        }
        Err(AmdViError::Timeout)
    }
}
