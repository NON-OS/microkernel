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

//! The `MkBootAggregate` record, read. The kernel writes it in
//! `src/security/boot_aggregate/record.rs`, where the layout is documented; a
//! host test encodes with that file and parses with this one.

/// The length of the record.
pub const BOOT_AGGREGATE_LEN: usize = 20;

/// What the kernel did with the boot aggregate of the programs it carries.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Aggregate {
    /// The check has not run yet.
    NotYet,
    /// This kernel was built without the check: no aggregate was looked at.
    NotBuiltIn,
    /// Every program manifest proved under one root at boot, a signed release
    /// root or a development one built into the kernel.
    Proved { release_root: bool },
    /// The aggregate was refused, with the reason code of the record.
    Refused(u8),
}

/// The record, or `None` for one of another version or an unknown state.
pub fn parse_boot_aggregate(r: &[u8; BOOT_AGGREGATE_LEN]) -> Option<Aggregate> {
    if r[0] != 1 {
        return None;
    }
    Some(match r[1] {
        0 => Aggregate::NotYet,
        1 => Aggregate::Proved { release_root: r[10] == 2 },
        2 => Aggregate::Refused(r[2]),
        3 => Aggregate::NotBuiltIn,
        _ => return None,
    })
}
