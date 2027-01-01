// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! The block wire row of the table of the block layer: one disk per unit of
//! each endpoint, keyed endpoint << 16 | unit.

use super::super::backend::Backend;
use super::super::disk::Disk;
use super::endpoint::Endpoint;
use super::map::map_wire_error;
use super::target::units;
use super::{ops, read, table, write};

const fn key(index: u8, unit: u16) -> u32 {
    (index as u32) << 16 | unit as u32
}

const fn index(k: u32) -> u8 {
    (k >> 16) as u8
}

const fn unit(k: u32) -> u16 {
    k as u16
}

pub(in super::super) static WIRE: Disk = Disk {
    shown: |k| table::shown(index(k)),
    announced: |k| table::shown(index(k)),
    capacity: |k| ops::capacity(index(k), unit(k)).map_err(map_wire_error),
    read: |k, lba, out| read::read_blocks(index(k), unit(k), lba, out).map_err(map_wire_error),
    write: |k, lba, data| write::write_blocks(index(k), unit(k), lba, data).map_err(map_wire_error),
    flush: |k| ops::flush(index(k), unit(k)).map_err(map_wire_error),
    fits: |k| ops::sectors_fit(index(k), unit(k)),
    said: |k| table::said(index(k), unit(k)),
    copy_answers: false,
    by_table: || false,
    report: None,
    lent: None,
};

/// Every unit of every endpoint, in table order.
pub(in super::super) fn rows() -> impl Iterator<Item = Backend> {
    endpoints().flat_map(|(i, _)| rows_of(i))
}

/// Every endpoint with its index, in table order.
pub(in super::super) fn endpoints() -> impl Iterator<Item = (u8, &'static Endpoint)> {
    (0..table::count()).filter_map(|i| table::endpoint(i).map(|e| (i, e)))
}

/// Every unit of endpoint `i`.
pub(in super::super) fn rows_of(i: u8) -> impl Iterator<Item = Backend> {
    let n = table::endpoint(i).map_or(0, units);
    (0..n).map(move |u| Backend::of(&WIRE, key(i, u)))
}
