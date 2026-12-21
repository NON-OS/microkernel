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

//! The read of a load for a sender that is not a launcher (ADR 0004, rules 1
//! to 3): the lengths first, then the one shared budget, then the bytes.

use nonos_app_skeleton::clients::vfs::lookup;
use nonos_libc::mk_uptime_ms;

#[cfg(feature = "nonos-staged-load")]
use super::artifacts::RECORDS;
use super::artifacts::{path, Artifacts, EXTS};
use crate::protocol::{EAGAIN, EINVAL, EPERM};
use crate::server::load_budget::{LoadBudget, LOAD_BUDGET};

/// The largest store file a sender that is not a launcher may have read.
pub(super) const OPEN_BYTES_MAX: u32 = 16 * 1024 * 1024;

// The least a load can cost: four empty files, each read to one byte past.
const LEAST_COST: u64 = 4;

/// The four files of `name` read for a sender that is not a launcher, or
/// the errno that refuses it.
pub(super) fn read_open(pid: u32, name: &[u8], budget: &mut LoadBudget) -> Result<Artifacts, i32> {
    // A failing clock refuses, so the bucket never runs on a time it lacks.
    let now_ms = u64::try_from(mk_uptime_ms()).map_err(|_| EAGAIN)?;
    if budget.left(now_ms) < LEAST_COST {
        return Err(EAGAIN);
    }
    let lens = lengths(pid, name)?;
    // Each read may take one byte past its length, so that byte is charged too.
    let cost = lens
        .iter()
        .try_fold(0u64, |sum, &len| sum.checked_add(u64::from(len))?.checked_add(1))
        .ok_or(EPERM)?;
    // A set that costs more than the whole bucket would never fit: waiting
    // cannot serve it, so it is refused as too large, not as busy.
    if cost > LOAD_BUDGET {
        return Err(EPERM);
    }
    if !budget.charge(now_ms, cost) {
        return Err(EAGAIN);
    }
    Artifacts::read_within(pid, name, lens).ok_or(EINVAL)
}

/// The four lengths vfs gives: EINVAL for a file missing or a directory,
/// EPERM for one past `OPEN_BYTES_MAX`, either before any file is read.
#[cfg(not(feature = "nonos-staged-load"))]
fn lengths(pid: u32, name: &[u8]) -> Result<[u32; 4], i32> {
    let mut lens = [0u32; 4];
    for (len, ext) in lens.iter_mut().zip(EXTS) {
        let Ok(Some((size, false))) = lookup(pid, &path(name, ext)) else {
            return Err(EINVAL);
        };
        *len = u32::try_from(size).ok().filter(|&l| l <= OPEN_BYTES_MAX).ok_or(EPERM)?;
    }
    Ok(lens)
}

/// The four lengths vfs gives: EINVAL for a file missing or a directory,
/// EPERM for an image past `OPEN_BYTES_MAX` or a record past its kernel
/// bound, either before any file is read.
#[cfg(feature = "nonos-staged-load")]
fn lengths(pid: u32, name: &[u8]) -> Result<[u32; 4], i32> {
    let mut lens = [0u32; 4];
    let caps = [OPEN_BYTES_MAX, RECORDS[0], RECORDS[1], RECORDS[2]];
    for ((len, ext), cap) in lens.iter_mut().zip(EXTS).zip(caps) {
        let Ok(Some((size, false))) = lookup(pid, &path(name, ext)) else {
            return Err(EINVAL);
        };
        *len = u32::try_from(size).ok().filter(|&l| l <= cap).ok_or(EPERM)?;
    }
    Ok(lens)
}
