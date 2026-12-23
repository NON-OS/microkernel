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
//! The census rows the no-IOMMU posture holds (src/hardware/boot_census/
//! dma_hold.rs, which census_tests.rs mounts beside the rule): the counts of a QEMU q35
//! boot with no remapping unit, where virtio-blk holds the storage slot and
//! AHCI, virtio-net, xHCI and HDA are refused.

use super::dma_hold::{hold_unconfined, Dma, NONE_MAY, ONE_EACH};
use super::rule::{census, Class, Count, Facts, Seen};

fn q35() -> Facts {
    let n =
        |expected, up| Count { expected, up, unclaimed_by: Some("a driver"), ..Count::default() };
    Facts {
        storage: n(2, 1),
        network: n(1, 0),
        usb: n(1, 0),
        audio: n(1, 0),
        display: n(1, 1),
        ..Facts::default()
    }
}

fn seen(f: &Facts, class: Class) -> Seen {
    let c = census(f);
    c.rows.iter().find(|r| r.class == class).map(|r| r.seen).expect("every class has a row")
}

#[test]
fn the_allowlist_holds_the_bus_masters_past_their_slot_with_its_reason() {
    let mut f = q35();
    hold_unconfined(&mut f, Dma::OneEach);
    for (c, class) in [(f.network, Class::Network), (f.usb, Class::Usb), (f.audio, Class::Audio)] {
        assert_eq!((c.expected, c.held, c.held_why), (0, 1, Some(ONE_EACH)), "{class:?}");
        assert_eq!(seen(&f, class), Seen::Held, "{class:?} is held, not missing");
    }
    let s = f.storage;
    assert_eq!(
        (s.expected, s.up, s.held, s.held_why),
        (1, 1, 1, Some(ONE_EACH)),
        "AHCI past the slot"
    );
    assert_eq!(seen(&f, Class::Storage), Seen::Up, "virtio-blk holds the slot");
    assert_eq!((f.display.held, seen(&f, Class::Display)), (0, Seen::Up));
}

#[test]
fn a_slot_nothing_came_up_in_is_missing_and_a_refused_posture_holds_every_one() {
    let mut f = q35();
    f.storage = Count { expected: 1, up: 0, ..Count::default() };
    hold_unconfined(&mut f, Dma::OneEach);
    assert_eq!(seen(&f, Class::Storage), Seen::Missing, "the slot was free: not the posture");
    let mut f = q35();
    hold_unconfined(&mut f, Dma::NoneMay);
    assert_eq!((f.storage.held, f.storage.held_why), (1, Some(NONE_MAY)));
    assert_eq!(f.usb.held_why, Some(NONE_MAY));
}

#[test]
fn a_confining_unit_holds_nothing() {
    let mut f = q35();
    hold_unconfined(&mut f, Dma::Confined);
    assert_eq!(f, q35());
    assert_eq!(seen(&f, Class::Usb), Seen::Missing);
}
