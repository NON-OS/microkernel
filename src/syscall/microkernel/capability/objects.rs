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

//! The table calls of the capability core (docs/architecture/08-target-syscall-
//! surface.md, KCPY KMNT KMOV KDEL KRVK KIDN), each one `step` of
//! `capabilities::core` for the calling process under `capabilities::held`.
//! A handle names a slot in the table of the caller; a capability reaches
//! another process only by IPC transfer. The caller is the thread group,
//! so every thread of a process acts on the one table of the process.

use super::args::{handle as h, rights as rights_of};
use crate::capabilities::core::Call;
use crate::capabilities::held;
use crate::syscall::microkernel::errnos::{ERRNO_FAULT, ERRNO_NOMEM, ERRNO_SRCH};
use crate::usercopy::copy_to_user;

/// The calling process: its thread group (or the pid of the thread) and the
/// key of the process the thread belongs to, so a thread whose leader has
/// ended, its pid since reused, reaches no table (ESRCH).
pub(super) fn caller() -> Option<(u32, usize)> {
    let pid = crate::process::current_pid()?;
    crate::process::with_process(pid, |pcb| group_and_key(pid, pcb))
}

/// The thread group of thread `pid` (its own pid when it has none) and the
/// key of its process, from its record.
pub(super) fn group_and_key(
    pid: u32,
    pcb: &crate::process::nonos_core::ProcessControlBlock,
) -> (u32, usize) {
    let g = pcb.thread_group_id();
    (if g != 0 { g } else { pid }, held::key_of(pcb))
}

fn run(call: Call) -> i64 {
    match caller() {
        Some((c, key)) => match held::run(c, key, call) {
            Ok(()) => 0,
            Err(held::RunFail::Refused(e)) => super::errno_of::refused(e),
            Err(held::RunFail::NoMemory) => ERRNO_NOMEM,
        },
        None => ERRNO_SRCH,
    }
}

fn done(r: Result<i64, i64>) -> i64 {
    r.unwrap_or_else(|e| e)
}

/// `cap_copy(src, dst, rights)`: a derived copy into the empty `dst`.
pub fn sys_obj_copy(src: u64, dst: u64, rights: u64) -> i64 {
    done((|| Ok(run(Call::Copy { src: h(src)?, dst: h(dst)?, rights: rights_of(rights)? })))())
}

/// `cap_mint(src, dst, rights, badge)`: a badged copy of an unbadged
/// endpoint or notification.
pub fn sys_obj_mint(src: u64, dst: u64, rights: u64, badge: u64) -> i64 {
    done((|| {
        let (src, dst, rights) = (h(src)?, h(dst)?, rights_of(rights)?);
        Ok(run(Call::Mint { src, dst, rights, badge }))
    })())
}

/// `cap_move(src, dst)`: to another slot of the table of the caller.
pub fn sys_obj_move(src: u64, dst: u64) -> i64 {
    done((|| Ok(run(Call::Move { src: h(src)?, dst: h(dst)? })))())
}

/// `cap_delete(slot)`: its children hang off its parent.
pub fn sys_obj_delete(slot: u64) -> i64 {
    h(slot).map_or_else(|e| e, |slot| run(Call::Delete { slot }))
}

/// `cap_revoke(slot)`: everything derived from it, in every table.
pub fn sys_obj_revoke(slot: u64) -> i64 {
    h(slot).map_or_else(|e| e, |slot| run(Call::Revoke { slot }))
}

/// `cap_identify(h, out)`: writes kind (u8), rights (u16) and badge (u64),
/// little-endian, 11 bytes, at `out`.
///
/// It reads the slot of the caller and is not a `step`: Formal.Cap states
/// "`cap_identify` changes no state and is not a step"
/// (formal/Formal/Cap/Spec.lean). Knowing a badge gives its holder nothing
/// more: `mint` takes only a source with `k.badge = 0` (Spec.lean,
/// `Step.mint`; the core AlreadyBadged), so a badge cannot be set again,
/// and every IPC step takes the badge from the capability, never from the
/// sender. So no right gates it beyond holding the slot.
pub fn sys_obj_identify(slot: u64, out: u64) -> i64 {
    let slot = match h(slot) {
        Ok(slot) => slot,
        Err(e) => return e,
    };
    let Some((c, key)) = caller() else { return ERRNO_SRCH };
    let (kind, rights, badge) = match held::identify(c, key, slot) {
        Ok(k) => k,
        Err(e) => return super::errno_of::cap(e),
    };
    let mut b = [0u8; 11];
    b[0] = kind;
    b[1..3].copy_from_slice(&rights.to_le_bytes());
    b[3..11].copy_from_slice(&badge.to_le_bytes());
    copy_to_user(out, &b).map_or(ERRNO_FAULT, |()| 0)
}
