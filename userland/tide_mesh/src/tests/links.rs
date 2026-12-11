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

//! Only the local link is heard. A packet from an address a router would
//! forward, or one that crossed a router, is refused before it is read
//! and changes nothing; so is one from a second machine.

use super::fixtures::{local, paired, shower, typer, SHOWER, TYPER};
use crate::{Addr, Door, MeshError, Seen, HOPS};

fn from(from: Addr) -> Seen {
    Seen { from, hops: HOPS }
}

#[test]
fn an_address_is_local_only_in_the_two_link_local_ranges() {
    let v6 = |a: u8, b: u8| Addr::V6([a, b, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1]);
    assert!(v6(0xfe, 0x80).link_local() && v6(0xfe, 0xbf).link_local());
    for (a, b) in [(0xfe, 0xc0), (0xfe, 0x7f), (0xfd, 0x80), (0x20, 0x01), (0xff, 0x02), (0, 0)] {
        assert!(!v6(a, b).link_local(), "{a:02x}{b:02x}::/16");
    }
    assert!(Addr::V4([169, 254, 0, 1]).link_local() && Addr::V4([169, 254, 255, 9]).link_local());
    for a in [[169, 253, 0, 1], [168, 254, 0, 1], [10, 0, 0, 1], [192, 168, 1, 1], [127, 0, 0, 1]] {
        assert!(!Addr::V4(a).link_local(), "{a:?}");
    }
}

#[test]
fn a_door_admits_the_local_link_and_then_one_machine() {
    let mut door = Door::default();
    let routed = from(Addr::V6([0x20, 0x01, 0xd, 0xb8, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1]));
    assert_eq!(door.admit(&routed), Err(MeshError::OffLink));
    for hops in [0, 1, 64, 254] {
        assert_eq!(door.admit(&Seen { hops, ..SHOWER }), Err(MeshError::OffLink), "{hops} hops");
    }
    assert_eq!(door.peer(), None, "a refused packet is no peer");
    assert_eq!(door.admit(&SHOWER), Ok(()));
    assert_eq!(door.admit(&TYPER), Err(MeshError::Other));
    assert_eq!(door.admit(&from(Addr::V4([169, 254, 0, 1]))), Err(MeshError::Other));
    assert_eq!((door.admit(&SHOWER), door.peer()), (Ok(()), Some(SHOWER.from)));
}

#[test]
fn a_packet_from_off_the_link_is_not_read_and_ends_nothing() {
    let (mut a, hello) = shower(11);
    let mut b = typer(11, &a.code().shown());
    let routed = from(Addr::V4([192, 168, 1, 7]));
    assert_eq!(b.hear(&routed, &hello).err(), Some(MeshError::OffLink));
    assert_eq!(b.hear(&Seen { hops: 254, ..SHOWER }, &hello).err(), Some(MeshError::OffLink));
    let reply = b.hear(&SHOWER, &hello).expect("the hello is still awaited").say.expect("a reply");
    assert_eq!(a.hear(&routed, &reply).err(), Some(MeshError::OffLink));
    let commit = a.hear(&TYPER, &reply).expect("the reply is still awaited").say.expect("commit");
    let third = from(Addr::V6(local(3)));
    assert_eq!(b.hear(&third, &commit).err(), Some(MeshError::Other), "a second machine");
    assert!(b.hear(&SHOWER, &commit).is_ok(), "and the first is still heard");
}

#[test]
fn a_pair_opens_frames_from_its_peer_on_the_link_only() {
    let (mut a, mut b) = paired(12);
    let frame = a.seal(1, b"x").expect("seals");
    assert_eq!(b.open(&from(Addr::V6(local(9))), &frame).err(), Some(MeshError::Other));
    assert_eq!(b.open(&Seen { hops: 63, ..SHOWER }, &frame).err(), Some(MeshError::OffLink));
    assert_eq!(b.open(&SHOWER, &frame), Ok((1, b"x".to_vec())), "refusals cost no frame");
}
