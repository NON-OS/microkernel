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

//! What one disk asked for the boot disk comes to
//! (src/hardware/block_device/boot_row_rule.rs): a failed read is never a
//! disk without NONOS, except where the disk cannot be the boot disk or its
//! live driver said no disk is at that unit.

use super::boot_row_rule::{empty_unit, row_of, Asked, RowClass};
use super::BlockDeviceError as E;

const ALL: [E; 14] = [
    E::Dead,
    E::Stale,
    E::AccessDenied,
    E::InvalidArgument,
    E::OversizedRequest,
    E::OutOfRange,
    E::DeviceFailure,
    E::Unsupported,
    E::NoCallerPid,
    E::TransportFailure,
    E::ProtocolMismatch,
    E::BlockSize,
    E::NotReady,
    E::ReadOnly,
];

fn row(a: Asked<u8>, b_named: bool, serving: bool) -> RowClass<u8> {
    row_of(a, b_named, serving)
}

#[test]
fn a_layout_is_the_boot_disk_only_when_it_names_b_or_none_is_named() {
    let named = Asked::Layout { names_b: true, at: 7 };
    let other = Asked::Layout { names_b: false, at: 7 };
    for serving in [false, true] {
        assert_eq!(row(named, true, serving), RowClass::Keep(7));
        assert_eq!(row(other, true, serving), RowClass::Other(7));
        assert_eq!(row(other, false, serving), RowClass::Keep(7), "the first NONOS disk");
    }
}

#[test]
fn a_disk_read_whole_is_empty_or_not_it() {
    assert_eq!(row(Asked::Whole { names_b: true }, true, true), RowClass::Empty);
    for b_named in [false, true] {
        assert_eq!(row(Asked::Whole { names_b: false }, b_named, true), RowClass::NotIt);
        assert_eq!(row(Asked::NotFit, b_named, false), RowClass::NotIt);
    }
}

#[test]
fn an_unread_sector_holds_the_walk_unless_the_disk_cannot_be_the_boot_disk() {
    for e in ALL {
        let named = Asked::SectorFailed { names_b: true, e };
        let other = Asked::SectorFailed { names_b: false, e };
        assert_eq!(row(named, true, true), RowClass::Unread(e), "{e:?} on the boot disk");
        assert_eq!(row(other, false, true), RowClass::Unread(e), "{e:?} with none named");
        assert_eq!(row(other, true, true), RowClass::NotIt, "{e:?} on a disk not naming B");
    }
}

#[test]
fn only_an_empty_unit_of_a_serving_driver_is_passed_over() {
    let empty: Vec<E> = ALL.into_iter().filter(|&e| empty_unit(e)).collect();
    assert_eq!(empty, [E::Dead, E::OutOfRange]);
    for e in ALL {
        for b_named in [false, true] {
            let size = row(Asked::NoSize(e), b_named, true);
            let want = if empty_unit(e) { RowClass::NotIt } else { RowClass::Unread(e) };
            assert_eq!(size, want, "{e:?}");
            assert_eq!(row(Asked::NoSize(e), b_named, false), RowClass::Unread(e), "{e:?} gone");
            assert_eq!(row(Asked::NoTable(e), b_named, true), RowClass::Unread(e), "{e:?}");
        }
    }
}
