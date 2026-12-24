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

//! The rollback part of the `MkBootFacts` record, read. The kernel writes it
//! in `src/security/boot/facts_record.rs`, where the layout is documented; a
//! host test encodes with that file and parses with this one.

pub const BOOT_FACTS_LEN: usize = 32;
const VERSION: u16 = 1;

/// Who keeps the floor the kernel was held to.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FloorKeeper {
    /// Nobody: the machine keeps no floor.
    Nobody,
    /// A record on the disk alone.
    Disk,
    Tpm,
}

/// Whose keys the loader found over the kernel.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum KeyClass {
    /// The loader did not say.
    Unsaid,
    /// The keys the project publishes for its releases.
    Release,
    Development,
}

/// The rollback check of the loader.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RollbackRecord {
    /// The loader handed over no record.
    Absent,
    /// It handed over one the kernel could not take.
    Refused,
    /// The rollback index of the running kernel, the floor before it ran,
    /// and whose keys signed it.
    Checked { keeper: FloorKeeper, index: u64, floor: u64, keys: KeyClass },
}

fn u64_at(r: &[u8], at: usize) -> u64 {
    let mut le = [0u8; 8];
    le.copy_from_slice(&r[at..at + 8]);
    u64::from_le_bytes(le)
}

/*
 * Strict: another version or length, an unknown state or key class, a nonzero reserved
 * byte, or a value beside a record that is not there is refused, so a record
 * from a newer kernel is never half-read as this one.
 */
pub fn parse_boot_facts(r: &[u8]) -> Option<RollbackRecord> {
    if r.len() != BOOT_FACTS_LEN
        || r[0..2] != VERSION.to_le_bytes()
        || r[2..4] != (BOOT_FACTS_LEN as u16).to_le_bytes()
        || r[26..] != [0u8; 6]
    {
        return None;
    }
    let (index, floor) = (u64_at(r, 8), u64_at(r, 16));
    let empty = (r[4], r[5], index, floor, r[24]) == (0, 0, 0, 0, 0);
    let keeper = match r[4] {
        0 => FloorKeeper::Nobody,
        1 => FloorKeeper::Disk,
        2 => FloorKeeper::Tpm,
        _ => return None,
    };
    let keys = match r[24] {
        0 => KeyClass::Unsaid,
        1 => KeyClass::Release,
        2 => KeyClass::Development,
        _ => return None,
    };
    match r[25] {
        0 if empty => Some(RollbackRecord::Absent),
        1 if empty => Some(RollbackRecord::Refused),
        2 => Some(RollbackRecord::Checked { keeper, index, floor, keys }),
        _ => None,
    }
}
