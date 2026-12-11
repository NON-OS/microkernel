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
//! A publish in two steps, with the kernel calls passed in. ask: the
//! proposal checked strictly, its release named, a slot free (by age, with
//! no kernel call) and none held already by the asker, the person
//! asked on the kernel strip, the proposal kept for the ticket. done: only
//! the asker polls its ticket, and only an approval of exactly that digest
//! and nonce seals, and it seals the kept proposal. withdraw: only the
//! asker takes its ask back, and the kernel withdraws it once.

use alloc::vec::Vec;

use super::pending::{Entry, Pending};
use super::release::release_number;

pub const EINPROGRESS: i64 = -115;
const EACCES: i32 = -13;
const ENOENT: i32 = -2;
const EBUSY: i32 = -16;
const EINVAL: i32 = -22;

pub enum Done {
    Pending,
    Sealed(Vec<u8>),
}

/// `summary` is nonos_dev_listing::summary of the proposal under this key,
/// and `keyed` the app name that key was derived from: one name, or no ask,
/// so the name on the strip, the key and the kept proposal never differ.
pub fn ask(
    table: &mut Pending,
    pid: u32,
    proposal: &[u8],
    summary: Option<(&str, &str, [u8; 32])>,
    keyed: &[u8],
    nonce: [u8; 16],
    now_ms: u64,
    kernel_ask: impl FnOnce(&[u8; 32], &[u8; 16], u64, &[u8]) -> Result<u64, i64>,
) -> Result<u64, i32> {
    let (app, release, digest) = summary.ok_or(EINVAL)?;
    if app.as_bytes() != keyed {
        return Err(EINVAL);
    }
    let number = release_number(app, release).ok_or(EINVAL)?;
    if !table.has_room() || table.holds(pid) {
        table.sweep(now_ms);
    }
    if !table.has_room() || table.holds(pid) {
        return Err(EBUSY);
    }
    let ticket = kernel_ask(&digest, &nonce, number, app.as_bytes()).map_err(|e| e as i32)?;
    let proposal = proposal.to_vec();
    let app = app.as_bytes().to_vec();
    table.put(Entry { ticket, pid, proposal, digest, nonce, app, at_ms: now_ms });
    Ok(ticket)
}

pub fn done(
    table: &mut Pending,
    pid: u32,
    ticket: u64,
    apply: impl FnOnce(u64, &[u8; 32], &[u8; 16]) -> i64,
    seal: impl FnOnce(&[u8]) -> Option<Vec<u8>>,
) -> Result<Done, i32> {
    let e = table.find(ticket).ok_or(ENOENT)?;
    if e.pid != pid {
        return Err(EACCES);
    }
    match apply(ticket, &e.digest, &e.nonce) {
        EINPROGRESS => Ok(Done::Pending),
        0 => {
            let kept = table.take(ticket).ok_or(ENOENT)?;
            seal(&kept.proposal).map(Done::Sealed).ok_or(EINVAL)
        }
        rc => {
            table.take(ticket);
            Err(if rc as i32 == ENOENT { ENOENT } else { EACCES })
        }
    }
}

/// The asker takes its ask back: the kernel withdraws it from the strip,
/// once, and only then is the kept proposal dropped, whatever the kernel
/// answered (an ask already lapsed there is gone all the same); nothing is
/// sealed for it.
pub fn withdraw(
    table: &mut Pending,
    pid: u32,
    ticket: u64,
    kernel_withdraw: impl FnOnce(u64) -> i64,
) -> Result<(), i32> {
    let e = table.find(ticket).ok_or(ENOENT)?;
    if e.pid != pid {
        return Err(EACCES);
    }
    kernel_withdraw(ticket);
    table.take(ticket);
    Ok(())
}
