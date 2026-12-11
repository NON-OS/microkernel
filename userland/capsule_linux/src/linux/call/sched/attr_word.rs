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
//! The `struct sched_attr` of sched_setattr and sched_getattr, and what a
//! process without CAP_SYS_NICE may change with it. Pure, so the host
//! proofs hold it.

/// The first published size, and the size with the two clamp words.
pub const VER0: usize = 48;
pub const VER1: usize = 56;
const PAGE: usize = 4096;

pub const KEEP_POLICY: u64 = 0x08;
pub const KEEP_PARAMS: u64 = 0x10;
const UTIL_CLAMP: u64 = 0x20 | 0x40;
const ALL_FLAGS: u64 = 0x7f;

#[derive(Debug, PartialEq, Eq)]
pub enum Bad {
    /// A size out of bounds, or nonzero bytes past the struct known: E2BIG.
    Big,
    Invalid,
    /// The real-time and deadline policies, or a lower nice value: EPERM.
    Privilege,
    /// Utilization clamps, which this scheduler does not keep: EOPNOTSUPP.
    Unsupported,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Attr {
    pub policy: u32,
    pub flags: u64,
    pub nice: i32,
    pub priority: u32,
}

/// The size a guest gives: 0 means the first one.
pub fn size(raw: u32) -> Result<usize, Bad> {
    match raw as usize {
        0 => Ok(VER0),
        n if (VER0..=PAGE).contains(&n) => Ok(n),
        _ => Err(Bad::Big),
    }
}

fn u32_at(b: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]])
}

/// The struct from the `size` bytes the guest gave.
pub fn decode(b: &[u8]) -> Result<Attr, Bad> {
    if b.len() > VER1 && b[VER1..].iter().any(|x| *x != 0) {
        return Err(Bad::Big);
    }
    let flags = u32_at(b, 8) as u64 | (u32_at(b, 12) as u64) << 32;
    if flags & UTIL_CLAMP != 0 && b.len() < VER1 {
        return Err(Bad::Invalid);
    }
    let (policy, nice, priority) = (u32_at(b, 4), u32_at(b, 16) as i32, u32_at(b, 20));
    Ok(Attr { policy, flags, nice: nice.clamp(-20, 19), priority })
}

/// The nice value to keep, None to keep the one there, in the order Linux
/// checks: flags, policy and priority, privilege, then the clamps.
pub fn judge(a: &Attr, nice_now: i64) -> Result<Option<i64>, Bad> {
    if a.flags & !ALL_FLAGS != 0 {
        return Err(Bad::Invalid);
    }
    let policy = if a.flags & KEEP_POLICY != 0 { 0 } else { a.policy };
    match (policy, a.priority) {
        (0 | 3 | 5, 0) if (a.nice as i64) < nice_now => Err(Bad::Privilege),
        (0 | 3 | 5, 0) if a.flags & UTIL_CLAMP != 0 => Err(Bad::Unsupported),
        (0 | 3 | 5, 0) if a.flags & KEEP_PARAMS != 0 => Ok(None),
        (0 | 3 | 5, 0) => Ok(Some(a.nice as i64)),
        (1 | 2, 1..=99) | (6, 0) => Err(Bad::Privilege),
        _ => Err(Bad::Invalid),
    }
}

/// What sched_getattr writes: the policy SCHED_OTHER, the nice value, and
/// zero for every other field, cut to the size the guest has room for.
pub fn encode(nice: i64, room: usize) -> ([u8; VER1], usize) {
    let mut b = [0u8; VER1];
    let len = room.min(VER1);
    b[..4].copy_from_slice(&(len as u32).to_le_bytes());
    b[16..20].copy_from_slice(&(nice as i32).to_le_bytes());
    (b, len)
}
