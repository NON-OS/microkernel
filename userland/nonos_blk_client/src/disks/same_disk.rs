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

//! Whether the driver still names the part a row was made of: the same
//! size, the same block size, and the same model and serial when the row
//! had them. A part that gave no identity at the scan (virtio, or an
//! identify that failed) is held to its sizes alone; one that gave one
//! then and none now is another part. And whether the print a scan took
//! before reading a disk still holds after. Pure, for the host proofs.

/// A part as its driver described it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Seen<I> {
    /// In 512-byte sectors.
    pub sectors: u64,
    /// The block size of the disk, in bytes.
    pub block: u32,
    pub identity: Option<I>,
}

/// What the driver answered when asked again for the part behind a port.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer<I> {
    /// No part there now.
    Gone,
    /// The driver did not answer, with its status.
    Silent(i32),
    Part(Seen<I>),
}

/// Whether the part behind the port is the one in `row`; a driver that did
/// not answer is its status, not another part.
pub fn same_part<I: PartialEq>(row: &Seen<I>, now: Answer<I>) -> Result<bool, i32> {
    match now {
        Answer::Gone => Ok(false),
        Answer::Silent(status) => Err(status),
        Answer::Part(part) => Ok(same_disk(row, Some(&part))),
    }
}

/// `now` is `None` when the driver gave no part.
pub fn same_disk<I: PartialEq>(row: &Seen<I>, now: Option<&Seen<I>>) -> bool {
    now.is_some_and(|now| {
        let named = row.identity.is_none() || now.identity == row.identity;
        now.sectors == row.sectors && now.block == row.block && named
    })
}

/// Why a scanned disk has no print to install by.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoPrint {
    /// It read differently after the scan read it.
    Changed,
    /// Its print did not read, before or after.
    Unread,
}

/// The print of a disk the scan read, from the print taken `before` and
/// the one taken after, `now`.
pub fn scanned_print(before: Option<[u8; 32]>, now: Option<[u8; 32]>) -> Result<[u8; 32], NoPrint> {
    match (before, now) {
        (Some(b), Some(n)) if b == n => Ok(n),
        (Some(_), Some(_)) => Err(NoPrint::Changed),
        _ => Err(NoPrint::Unread),
    }
}

/// What identify answered now, read against `row`: a row with no name, as
/// a part gives when its identify failed at the scan, is held to its sizes
/// alone, so an identify that fails now is no name either.
pub fn identity_now<I, E>(row: &Seen<I>, now: Result<Option<I>, E>) -> Result<Option<I>, E> {
    match now {
        Err(_) if row.identity.is_none() => Ok(None),
        answer => answer,
    }
}
