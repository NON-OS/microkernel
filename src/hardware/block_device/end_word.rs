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

//! One recorded end of a boot disk driver, packed into one word so a reader
//! never sees the pid of one end beside the status of another, and whether
//! an end is believed. Pure, so `kernel_proofs` holds it.
//!
//! An end is written by the name the process runs under (end_slot.rs), and
//! a name proves nothing alone: it is believed only from the pid the kernel
//! spawned for that driver. That pid is in the state of the driver from its
//! spawn until a liveness check clears it after the exit, so the end is
//! bound the first time either side sees the two pids agree.

use super::boot_class::End;

const VALID: u64 = 1 << 63;
const SIGNAL: u64 = 1 << 62;
/// Init could not spawn the driver at all.
const REFUSED: u64 = 1 << 61;
/// Init left the driver out: the build, the profile or the person.
const LEFT_OUT: u64 = 1 << 60;
const PID: u64 = 0xFFFF_FFFF;

/// One end as written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Rec {
    pub pid: u32,
    /// The exit status; one past `i16` reads as `i32::MIN`, as no status
    /// the bring-up names lies there.
    pub status: i32,
    pub by_signal: bool,
    pub refused: bool,
    pub left_out: bool,
}

pub(super) fn pack(r: Rec) -> u64 {
    let status = i16::try_from(r.status).unwrap_or(i16::MIN);
    let status = u64::from(u16::from_ne_bytes(status.to_ne_bytes())) << 32;
    let flag = |on: bool, bit: u64| if on { bit } else { 0 };
    VALID
        | flag(r.by_signal, SIGNAL)
        | flag(r.refused, REFUSED)
        | flag(r.left_out, LEFT_OUT)
        | status
        | u64::from(r.pid)
}

pub(super) fn unpack(w: u64) -> Option<Rec> {
    if w & VALID == 0 {
        return None;
    }
    let low = u16::try_from((w >> 32) & 0xFFFF).ok()?;
    let status = match i16::from_ne_bytes(low.to_ne_bytes()) {
        i16::MIN => i32::MIN,
        s => i32::from(s),
    };
    Some(Rec {
        pid: u32::try_from(w & PID).ok()?,
        status,
        by_signal: w & SIGNAL != 0,
        refused: w & REFUSED != 0,
        left_out: w & LEFT_OUT != 0,
    })
}

/// Whether `r` is the end of the driver init spawned: a spawn init could
/// not make or left out, or an exit whose pid is the one the state holds
/// now (`spawned`) or held when the end was bound (`bound`).
pub(super) fn believed(r: &Rec, spawned: u32, bound: u32) -> bool {
    r.refused || r.left_out || (r.pid != 0 && (r.pid == spawned || r.pid == bound))
}

/// The statuses the bring-up names (process/exit/end_rule.rs).
pub(super) struct Codes {
    pub absent: i32,
    pub empty: i32,
    pub gave_up: i32,
}

/// What an end comes to.
pub(super) fn end_of(status: i32, by_signal: bool, c: &Codes) -> End {
    match status {
        _ if by_signal => End::Fault,
        s if s == c.absent => End::Absent,
        s if s == c.empty => End::Empty,
        s if s == c.gave_up => End::GaveUp,
        other => End::Other(other),
    }
}
