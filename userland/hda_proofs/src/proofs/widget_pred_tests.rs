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
//! A walked widget's predicates, one capability bit at a time: which
//! widgets are pins, which carry digital audio, which take the one format
//! this driver plays, and how many of its connections count.

use crate::constants::{
    PCM_BITS_16, PCM_RATE_48K, PINCAP_DP, PINCAP_HDMI, WCAP_DIGITAL, WCAP_POWER, WIDGET_TYPE_PIN,
};
use crate::controller::codec::widget::Widget;

fn caps(ty: u32, wcaps: u32, pin_caps: u32) -> Widget {
    let mut w = Widget::empty(0x14);
    w.wcaps = (ty << 20) | wcaps;
    w.pin_caps = pin_caps;
    w
}

#[test]
fn the_type_is_all_four_bits_of_the_field() {
    // 0xf is vendor defined and 0xc unassigned; neither is a pin (0x4).
    assert_eq!(caps(0xf, 0, 0).ty(), 0xf);
    assert!(!caps(0xc, 0, PINCAP_HDMI).is_digital(), "type 0xc read as a pin");
}

#[test]
fn a_pin_with_displayport_alone_or_hdmi_alone_is_digital() {
    assert!(caps(WIDGET_TYPE_PIN, 0, PINCAP_DP).is_digital());
    assert!(caps(WIDGET_TYPE_PIN, 0, PINCAP_HDMI).is_digital());
    assert!(!caps(WIDGET_TYPE_PIN, 0, 0).is_digital());
    assert!(caps(0, WCAP_DIGITAL, 0).is_digital(), "the digital bit was not read");
}

#[test]
fn power_control_is_its_own_bit() {
    assert!(caps(0, WCAP_POWER, 0).has_power());
    assert!(!caps(0, !WCAP_POWER & 0xf_ffff, 0).has_power());
}

#[test]
fn a_converter_plays_only_if_it_has_both_48_khz_and_16_bits() {
    let mut w = Widget::empty(0x02);
    for (pcm, plays) in
        [(PCM_RATE_48K | PCM_BITS_16, true), (PCM_RATE_48K, false), (PCM_BITS_16, false)]
    {
        w.pcm = pcm;
        assert_eq!(w.plays_48k16(), plays, "pcm {pcm:#x}");
    }
}

#[test]
fn only_the_connections_the_widget_listed_are_handed_out() {
    let mut w = Widget::empty(0x0c);
    w.conn[..3].copy_from_slice(&[0x02, 0x0b, 0x22]);
    w.n_conn = 2;
    assert_eq!(w.connections(), &[0x02, 0x0b]);
}
