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
//! Naming the machine's audio when it cannot play.
//! The access point's legacy rates from its Supported Rates and Extended
//! Supported Rates elements: every rate from 1 Mb/s to 54 Mb/s with its
//! basic bit, the HT and SAE hash-to-element membership selectors read as
//! requirements only when marked basic, at most sixteen kept, and the
//! 802.11b/g set when the AP lists none.

use nonos_wifi_core::dot11::ies::{ap_rates, Rates};

fn kept(r: &Rates) -> &[u8] {
    &r.rates[..r.len]
}

#[test]
fn both_elements_are_read_and_each_rate_keeps_its_basic_bit() {
    let r = ap_rates(&[1, 4, 0x82, 0x84, 0x0b, 0x16, 50, 2, 0x0c, 0x6c]);
    assert_eq!(kept(&r), [0x82, 0x84, 0x0b, 0x16, 0x0c, 0x6c]);
    assert!(!r.requires_ht && !r.requires_h2e);
}

#[test]
fn a_selector_is_a_requirement_only_when_marked_basic_and_never_a_rate() {
    let r = ap_rates(&[1, 3, 0x82, 0xff, 0xfb]);
    assert_eq!((kept(&r), r.requires_ht, r.requires_h2e), (&[0x82][..], true, true));
    let r = ap_rates(&[1, 3, 0x82, 0x7f, 0x7b]);
    assert_eq!((kept(&r), r.requires_ht, r.requires_h2e), (&[0x82][..], false, false));
}

#[test]
fn rates_outside_one_to_fifty_four_megabits_are_left_out() {
    // 0.5 Mb/s (1) and the first value past 54 Mb/s (109) are not rates.
    let r = ap_rates(&[1, 4, 0x01, 0x02, 0x6c, 0x6d]);
    assert_eq!(kept(&r), [0x02, 0x6c]);
}

#[test]
fn at_most_sixteen_rates_are_kept() {
    let mut tags = vec![1, 8];
    tags.extend(2..10u8);
    tags.extend([50, 12]);
    tags.extend(10..22u8);
    let r = ap_rates(&tags);
    assert_eq!(kept(&r), (2..18u8).collect::<Vec<_>>());
}

#[test]
fn an_ap_listing_no_rates_gets_the_80211bg_set() {
    let r = ap_rates(&[0, 4, b'h', b'o', b'm', b'e']);
    assert_eq!(kept(&r), [0x82, 0x84, 0x8b, 0x96, 0x0c, 0x12, 0x18, 0x24, 0x30, 0x48, 0x60, 0x6c]);
    let only_selectors = ap_rates(&[1, 1, 0xff]);
    assert_eq!(only_selectors.len, 12, "an HT-only AP lists no rate of its own");
}
