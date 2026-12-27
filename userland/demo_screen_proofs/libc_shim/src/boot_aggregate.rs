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

//! What the kernel did with the boot aggregate, as a development twin answers
//! it; the record and its reader are the files of the libc.

#[path = "../../../libc/src/boot_aggregate/record.rs"]
mod record;

pub use record::{parse_boot_aggregate, Aggregate, BOOT_AGGREGATE_LEN};

/// Every manifest proved under the development root the kernel carries.
pub fn boot_aggregate() -> Option<Aggregate> {
    let mut record = [0u8; BOOT_AGGREGATE_LEN];
    (record[0], record[1], record[10]) = (1, 1, 1);
    parse_boot_aggregate(&record)
}
