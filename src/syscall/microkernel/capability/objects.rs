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

use crate::capabilities::core::{Call, CapError};
use crate::capabilities::held;
use crate::syscall::microkernel::errnos::{ERRNO_AGAIN, ERRNO_BUSY, ERRNO_FAULT, ERRNO_INVAL, ERRNO_NOENT, ERRNO_PERM, ERRNO_SRCH};
use crate::usercopy::copy_to_user;

/// The calling process: its thread group (or the pid of the thread) and the
/// key of the process the thread belongs to, so a thread whose leader has
/// ended, its pid since reused, reaches no table (ESRCH).
fn caller() -> Option<(u32, usize)> {
    let pid = crate::process::current_pid()?;
    crate::process::with_process(pid, |pcb| {
        let g = pcb.thread_group_id();
        (if g != 0 { g } else { pid }, held::key_of(pcb))
    })
}

/// A refusal as an errno: what the caller can act on.
fn errno(e: CapError) -> i64 {
    match e {
        CapError::NoCaller => ERRNO_SRCH,
        CapError::BadHandle => ERRNO_INVAL,
        CapError::Empty => ERRNO_NOENT,
        CapError::Occupied => ERRNO_BUSY,
        CapError::RightsGrow | CapError::AlreadyBadged | CapError::NotMintable | CapError::ClassDenied => ERRNO_PERM,
        CapError::ClockExhausted => ERRNO_AGAIN,
    }
}

fn run(call: Call) -> i64 {
    match caller() {
        Some((c, key)) => held::run(c, key, call).map_or_else(errno, |()| 0),
        None => ERRNO_SRCH,
    }
}

fn h(x: u64) -> Option<u32> {
    u32::try_from(x).ok()
}

/// `cap_copy(src, dst, rights)`: a derived copy into the empty `dst`.
pub fn sys_obj_copy(src: u64, dst: u64, rights: u64) -> i64 {
    match (h(src), h(dst), u16::try_from(rights)) {
        (Some(src), Some(dst), Ok(rights)) => run(Call::Copy { src, dst, rights }),
        _ => ERRNO_INVAL,
    }
}

/// `cap_mint(src, dst, rights, badge)`: a badged copy of an unbadged
/// endpoint or notification.
pub fn sys_obj_mint(src: u64, dst: u64, rights: u64, badge: u64) -> i64 {
    match (h(src), h(dst), u16::try_from(rights)) {
        (Some(src), Some(dst), Ok(rights)) => run(Call::Mint { src, dst, rights, badge }),
        _ => ERRNO_INVAL,
    }
}

/// `cap_move(src, dst)`: to another slot of the table of the caller.
pub fn sys_obj_move(src: u64, dst: u64) -> i64 {
    match (h(src), h(dst)) {
        (Some(src), Some(dst)) => run(Call::Move { src, dst }),
        _ => ERRNO_INVAL,
    }
}

/// `cap_delete(slot)`: its children hang off its parent.
pub fn sys_obj_delete(slot: u64) -> i64 {
    h(slot).map_or(ERRNO_INVAL, |slot| run(Call::Delete { slot }))
}

/// `cap_revoke(slot)`: everything derived from it, in every table.
pub fn sys_obj_revoke(slot: u64) -> i64 {
    h(slot).map_or(ERRNO_INVAL, |slot| run(Call::Revoke { slot }))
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
    let (Some(slot), Some((c, key))) = (h(slot), caller()) else {
        return ERRNO_INVAL;
    };
    let Some((kind, rights, badge)) = held::identify(c, key, slot) else {
        return ERRNO_NOENT;
    };
    let mut b = [0u8; 11];
    b[0] = kind;
    b[1..3].copy_from_slice(&rights.to_le_bytes());
    b[3..11].copy_from_slice(&badge.to_le_bytes());
    copy_to_user(out, &b).map_or(ERRNO_FAULT, |()| 0)
}
