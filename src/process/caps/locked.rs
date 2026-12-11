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

//! The locked shell every change to the capability word of a process goes
//! through: the mutation lock, the binding of the token, the thread group a
//! change reaches, and the reissue that publishes it and moves the table.

use alloc::sync::Arc;
use alloc::vec::Vec;
use core::sync::atomic::Ordering;

use crate::capabilities::CapabilityToken;
use crate::process::core::ProcessControlBlock;

use super::super::api::with_process;
use super::mint::{mint, Binding};
use super::reissue::{reissue, Change, Member, Refusal};

/*
 * Lock order: taken under `address_space::lifecycle::holder` RELEASE (a
 * thread exit handing its ASID to a sibling rebinds the heir), and takes,
 * while held, the process table read lock (`group`, `with_process`), the
 * paging manager (`lookup_asid_for_process`), the boot session cell and a
 * PCB token and allowlist write locks. So nothing holding the process
 * table, the paging manager or a token lock may call grant, revoke,
 * install_spawn, join_group or rebind_address_space. The call sites are
 * listed, each with what it holds, in kernel_proofs
 * (`caps_lock_order_tests.rs`); a new one fails there until reviewed.
 */
pub(super) static MUTATE: spin::Mutex<()> = spin::Mutex::new(());

fn binding(pid: u32, epoch: u64) -> Option<Binding> {
    Some(Binding {
        pid,
        asid: crate::memory::paging::manager::lookup_asid_for_process(pid).unwrap_or(0),
        epoch,
        boot_nonce: crate::security::boot_session::nonce()?,
    })
}

pub(crate) fn new_token(pid: u32, bits: u64) -> Option<Arc<CapabilityToken>> {
    let epoch = with_process(pid, |pcb| pcb.revocation_epoch.load(Ordering::Acquire)).unwrap_or(0);
    mint(bits, binding(pid, epoch)?)
}

fn member(pcb: &ProcessControlBlock) -> Option<Member<'_>> {
    Some(Member { cells: pcb.authority_cells(), binding: binding(pcb.pid, 0)? })
}

/// The PCBs of `pid` thread group, `pid` first.
pub(super) fn group(pid: u32) -> Option<Vec<Arc<ProcessControlBlock>>> {
    let target = crate::process::core::PROCESS_TABLE.find_by_pid(pid)?;
    let tgid = target.thread_group_id();
    let mut all: Vec<_> = crate::process::core::PROCESS_TABLE
        .get_all_processes()
        .into_iter()
        .filter(|p| p.pid != pid && p.thread_group_id() == tgid)
        .collect();
    all.insert(0, target);
    Some(all)
}

pub(super) fn apply(
    pcbs: &[Arc<ProcessControlBlock>],
    from: u64,
    change: Change,
) -> Result<(), Refusal> {
    let members: Option<Vec<Member>> = pcbs.iter().map(|p| member(p)).collect();
    let done = reissue(&members.ok_or(Refusal::Unsigned)?, from, change);
    // Whatever reissue left (a refusal can withdraw everything), the table.
    if let Some(pcb) = pcbs.first() {
        follow_table(pcb);
    }
    done
}

/// Bring the capability table of `pcb` process to the word it holds now.
pub(super) fn follow_table(pcb: &ProcessControlBlock) {
    let key = crate::capabilities::held::key_of(pcb);
    let bits = pcb.caps_bits.load(Ordering::Acquire);
    crate::capabilities::held::set_class_mask(pcb.thread_group_id(), key, bits);
}

/*
 * A new thread copies the bits of its process before it is in the table, so a
 * grant or revoke of the group in that window does not reach it. Once it
 * is in the table and before it can run, it takes the bits the group holds
 * now; any later change finds it in the table.
 */
pub(crate) fn join_group(pcb: &Arc<ProcessControlBlock>) -> Option<()> {
    let _held = MUTATE.lock();
    let tgid = pcb.thread_group_id();
    let peers = crate::process::core::PROCESS_TABLE.get_all_processes();
    let peer = peers
        .iter()
        .filter(|p| p.pid != pcb.pid && p.thread_group_id() == tgid)
        .min_by_key(|p| p.pid != tgid)?;
    let bits = peer.caps_bits.load(Ordering::Acquire);
    if bits == pcb.caps_bits.load(Ordering::Acquire) {
        return Some(());
    }
    apply(core::slice::from_ref(pcb), bits, Change::Set(bits)).ok()
}
