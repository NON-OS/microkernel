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

//! The client addresses each virtio-blk instance by index under the name
//! that instance serves (the capsule protocol/instance.rs), and each name
//! is one the capsule manifest declares.

use crate::driver::Driver;
use crate::drivers::virtio_blk::instance::{name_of, MAX};

const MK: &str = include_str!("../../../capsule_driver_virtio_blk/Capsule.mk");

fn service(n: u8) -> Option<&'static str> {
    Driver::VirtioBlk.service(n).map(|s| core::str::from_utf8(s).expect("ascii"))
}

#[test]
fn instances_zero_one_and_two_are_named_by_index() {
    assert_eq!(service(0), Some("driver.virtio_blk0"));
    assert_eq!(service(1), Some("driver.virtio_blk1"));
    assert_eq!(service(2), Some("driver.virtio_blk2"));
}

#[test]
fn every_index_the_client_knows_is_one_the_capsule_serves_and_declares() {
    assert_eq!(usize::from(Driver::VirtioBlk.instances()), MAX);
    for n in 0..Driver::VirtioBlk.instances() {
        let name = service(n).expect("named");
        assert_eq!(Some(name), name_of(usize::from(n)), "instance {n}");
        assert!(MK.contains(&format!(":{name}")), "{name} is not in the manifest");
    }
    assert_eq!(service(Driver::VirtioBlk.instances()), None, "none past the last");
}
