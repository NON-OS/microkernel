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

//! The calls on the capability word of a process: what it holds, grant and revoke
//! over its threads, the spawn one-shot install, rebind, the declared word.

use core::sync::atomic::Ordering;

use crate::process::core::ProcessControlBlock;

use super::super::api::with_process;
use super::authority::publish;
use super::locked::{apply, follow_table, group, new_token, MUTATE};
use super::reissue::{Change, Refusal};

pub fn bits(pid: u32) -> Option<u64> {
    with_process(pid, |pcb| pcb.caps_bits.load(Ordering::Acquire))
}

/// Checks whether `pid` holds every bit in `mask`. Fail-closed on an
/// unknown pid.
pub fn has(pid: u32, mask: u64) -> bool {
    bits(pid).map(|b| (b & mask) == mask).unwrap_or(false)
}

/// Caller is responsible for any authority check before reaching here.
/// Reaches every thread of `pid` process.
pub fn grant(pid: u32, mask: u64) -> Option<()> {
    let _held = MUTATE.lock();
    let pcbs = group(pid)?;
    let from = pcbs[0].caps_bits.load(Ordering::Acquire);
    apply(&pcbs, from, Change::Grant(mask)).ok()?;
    crate::log::info!("[CAPS] pid={} granted {:#x}: {} thread(s) reissued", pid, mask, pcbs.len());
    Some(())
}

/// Reaches every thread of `pid` process; the next syscall of each thread is
/// decided on the reduced set.
pub fn revoke(pid: u32, mask: u64) -> Option<()> {
    let _held = MUTATE.lock();
    let pcbs = group(pid)?;
    let from = pcbs[0].caps_bits.load(Ordering::Acquire);
    match apply(&pcbs, from, Change::Revoke(mask)) {
        Ok(()) => {
            crate::log::info!(
                "[CAPS] pid={} revoked {:#x}: {} thread(s) reissued",
                pid,
                mask,
                pcbs.len()
            );
            Some(())
        }
        Err(Refusal::EpochExhausted) => {
            crate::log::log_error!(
                "[CAPS] pid={} revocation epoch exhausted: revoke refused, every capability withdrawn",
                pid
            );
            None
        }
        Err(Refusal::Unsigned) => None,
    }
}

/// Carries out a change `syscall::microkernel::capability::decide` returned.
/// A whole-set replacement is not a syscall to make and is refused.
pub(crate) fn carry_out(pid: u32, change: Change) -> Option<()> {
    match change {
        Change::Grant(mask) => grant(pid, mask),
        Change::Revoke(mask) => revoke(pid, mask),
        Change::Set(_) => None,
    }
}

/// The bits `pid` signed manifest declares, for the deny path.
pub fn declare(pid: u32, envelope: u64) -> Option<()> {
    with_process(pid, |pcb| pcb.declared_caps.store(envelope, Ordering::Release))
}

/// Record that the spawn gate withheld Debug from `pid`, for `MkProcStat`.
pub fn mark_debug_withheld(pid: u32) {
    with_process(pid, |pcb| pcb.debug_withheld.store(true, Ordering::Relaxed));
}

/// One-shot manifest install. Replaces whatever inheritance-derived
/// token the PCB was born with. A second call is rejected so a stale
/// spawn path cannot re-issue authority.
pub fn install_spawn(pid: u32, mask: u64) -> Option<()> {
    let _held = MUTATE.lock();
    with_process(pid, |pcb| {
        let fresh = new_token(pcb.pid, mask)?;
        pcb.caps_manifest_installed
            .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
            .ok()
            .map(|_| {
                publish(&pcb.authority_cells(), fresh);
                follow_table(pcb);
            })
    })
    .flatten()
}

/// Refresh the stored token after the address space of the PCB has been
/// established. Constructors call this after `lifecycle::allocate` or
/// `lifecycle::inherit` so `subject_asid` reflects the real value
/// before the PCB is reachable through the process table.
pub(crate) fn rebind_address_space(pcb: &ProcessControlBlock) -> Option<()> {
    let _held = MUTATE.lock();
    let bits = pcb.caps_bits.load(Ordering::Acquire);
    let fresh = new_token(pcb.pid, bits)?;
    publish(&pcb.authority_cells(), fresh);
    Some(())
}
