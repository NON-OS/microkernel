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
//! A boot that leaves the network off (net_hold.rs, which census_tests.rs
//! mounts beside the rule): the e1000 of a QEMU q35 cell no driver took
//! because the person did not turn the network on at setup is held for that,
//! and the census stays green; a card a network boot does not bring up is
//! still missing.

use super::dma_hold::{hold_unconfined, Dma, ONE_EACH};
use super::net_hold::{hold_network, off, PROFILE_OFF, SETUP_OFF};
use super::rule::{census, Class, Count, Facts, Seen, Tally};

/// The counts of the q35-iommu-nic-e1000 boot: the e1000 unclaimed, the rest up.
fn e1000_cell() -> Facts {
    let n = |expected, up| Count { expected, up, ..Count::default() };
    Facts {
        storage: n(2, 2),
        network: Count {
            expected: 1,
            up: 0,
            unclaimed_by: Some("driver_e1000"),
            ..Count::default()
        },
        usb: n(1, 1),
        display: n(1, 1),
        keyboard: n(1, 1),
        pointer: n(1, 1),
        ..Facts::default()
    }
}

fn row(f: &Facts) -> (Seen, u8, u8) {
    let c = census(f);
    let r = c.rows.iter().find(|r| r.class == Class::Network).expect("a network row");
    (r.seen, r.expected, r.up)
}

#[test]
fn the_profile_and_the_setup_choice_each_say_why_the_network_is_off() {
    assert_eq!(off(false, true), Some(PROFILE_OFF));
    assert_eq!(off(false, false), Some(PROFILE_OFF), "the profile is said first");
    assert_eq!(off(true, false), Some(SETUP_OFF));
    assert_eq!(off(true, true), None);
    assert_ne!(PROFILE_OFF, SETUP_OFF);
}

#[test]
fn a_card_the_boot_left_off_is_held_and_the_census_green() {
    let mut f = e1000_cell();
    assert_eq!(row(&f).0, Seen::Missing, "without the rule, as the cell said it");
    hold_network(&mut f, off(true, false));
    assert_eq!(row(&f), (Seen::Held, 0, 0));
    assert_eq!(
        (f.network.held, f.network.held_why, f.network.unclaimed_by),
        (1, Some(SETUP_OFF), None)
    );
    assert!(Tally::of(&census(&f).rows).green(), "green");
}

#[test]
fn a_card_a_network_boot_does_not_bring_up_is_still_missing() {
    let mut f = e1000_cell();
    hold_network(&mut f, off(true, true));
    assert_eq!(f, e1000_cell());
    assert_eq!(row(&f).0, Seen::Missing);
}

#[test]
fn the_network_off_is_the_reason_given_before_a_dma_posture() {
    let mut f = e1000_cell();
    hold_network(&mut f, off(true, false));
    hold_unconfined(&mut f, Dma::OneEach);
    assert_eq!(f.network.held_why, Some(SETUP_OFF), "not {ONE_EACH:?}");
}

#[test]
fn the_kernel_holds_a_network_left_off_before_its_dma_posture() {
    let gather = include_str!("../../../src/hardware/boot_census/gather.rs");
    let held = gather
        .find("hold_network(&mut f, off(profile, crate::boot::handoff::setup().network()));")
        .expect("the census asks the setup choice");
    assert!(gather.contains("let profile = crate::boot::handoff::boot_profile().network();"));
    let dma = gather.find("hold_unconfined(&mut f, dma());").expect("the DMA posture");
    assert!(held < dma);
}
