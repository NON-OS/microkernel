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

//! The System screen's two kernel reads, each a fixed answer: a boot census
//! with one device class missing, and a battery charging at 57% on AC.

const CENSUS: &[u8] = b"[CENSUS] battery up expected=1 up=1\n\
[CENSUS] ac up expected=1 up=1\n\
[CENSUS] lid absent expected=0 up=0 why=firmware declares none\n\
[CENSUS] thermal up expected=1 up=1\n\
[CENSUS] keyboard up expected=1 up=1\n\
[CENSUS] pointer missing expected=1 up=0 why=no driver bound\n\
[CENSUS] display up expected=1 up=1\n\
[CENSUS] storage up expected=1 up=1\n\
[CENSUS] network up expected=1 up=1\n\
[CENSUS] usb up expected=1 up=1\n\
[CENSUS] audio up expected=1 up=1\n\
[CENSUS] summary up=9 absent=1 held=0 missing=1 verdict=red\n";

/// The census's lines, cut to what `out` holds.
pub fn boot_census(out: &mut [u8]) -> i64 {
    let n = CENSUS.len().min(out.len());
    out[..n].copy_from_slice(&CENSUS[..n]);
    n as i64
}

/// 57%, present, charging, AC known and online.
pub fn battery_state() -> i64 {
    57 | 1 << 8 | 1 << 9 | 1 << 11 | 1 << 12
}

#[path = "../../libc/src/boot_aggregate/record.rs"]
mod aggregate_record;
pub use aggregate_record::Aggregate;
use aggregate_record::{parse_boot_aggregate, BOOT_AGGREGATE_LEN};

/// A development twin: every manifest proved under the root it carries.
pub fn boot_aggregate() -> Option<Aggregate> {
    let mut record = [0u8; BOOT_AGGREGATE_LEN];
    (record[0], record[1], record[10]) = (1, 1, 1);
    parse_boot_aggregate(&record)
}
