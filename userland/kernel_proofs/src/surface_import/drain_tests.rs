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
//! The drains: an unimport, an exit, a device release and an attach release
//! each take out their own imports, leaving nothing the device can reach.

extern crate alloc;

use alloc::vec;
use alloc::vec::Vec;

use super::fixture::{frames, import};
use super::model::Domain;
use super::runs::{map_runs, Mapped, Space, PAGE};
use super::table_rule::{for_attach, for_device, for_pid, held_by, take_one, take_where, UnimportError};

#[test]
fn unimport_unmaps_and_invalidates_before_the_record_is_gone() {
    let mut d = Domain::default();
    let mut list = vec![import(1, 7, 40, 0x11)];
    assert_eq!(map_runs(&mut d, list[0].iova, &list[0].runs), Mapped::All);
    assert_eq!(take_one(&mut list, 8, 1), Err(UnimportError::NotHolder));
    assert_eq!(take_one(&mut list, 7, 9), Err(UnimportError::Unknown));
    let gone = take_one(&mut list, 7, 1).expect("the holder's own import");
    assert!(d.unmap(gone.iova, gone.length));
    assert!(list.is_empty());
    for i in 0..frames().len() as u64 {
        assert!(!d.reaches(gone.iova + i * PAGE), "IOTLB still holds page {i}");
    }
    assert_eq!(d.invalidations, 1);
}

#[test]
fn exit_device_release_and_attach_release_each_drain_their_own() {
    let mut list = vec![
        import(1, 7, 40, 0x11),
        import(2, 7, 40, 0x12),
        import(3, 7, 41, 0x11),
        import(4, 9, 40, 0x11),
    ];
    assert_eq!(held_by(&list, 7), 3);
    let attach = take_where(&mut list, |i| for_attach(i, 7, 0x12));
    assert_eq!(attach.iter().map(|i| i.id).collect::<Vec<_>>(), [2]);
    let device = take_where(&mut list, |i| for_device(i, 7, 41));
    assert_eq!(device.iter().map(|i| i.id).collect::<Vec<_>>(), [3]);
    let exit = take_where(&mut list, |i| for_pid(i, 7));
    assert_eq!(exit.iter().map(|i| i.id).collect::<Vec<_>>(), [1]);
    assert_eq!(list.iter().map(|i| i.id).collect::<Vec<_>>(), [4], "another holder's stays");
}

#[test]
fn an_exit_leaves_nothing_in_the_domain() {
    let mut d = Domain::default();
    let mut list = vec![import(1, 7, 40, 0x11), import(2, 7, 40, 0x12)];
    for i in &list {
        assert_eq!(map_runs(&mut d, i.iova, &i.runs), Mapped::All);
    }
    for i in take_where(&mut list, |i| for_pid(i, 7)) {
        assert!(d.unmap(i.iova, i.length));
    }
    assert!(d.pages.is_empty() && d.cached.is_empty());
    assert_eq!(d.invalidations, 2);
}
