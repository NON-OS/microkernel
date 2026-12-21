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

//! The codec rules a description is read by, each at its edge: a pin's
//! device field and which connectivities are jacks; which widgets pick
//! one input and which open an input amplifier; a connection list cut
//! where the codec stops answering; and a walk that reads no further
//! than the widget cap, or not at all without an audio function group.

use crate::constants::{
    FUNCTION_GROUP_AUDIO, PARAM_FUNCTION_GROUP_TYPE, PARAM_SUBNODE_COUNT, WCAP_IN_AMP,
    WIDGET_TYPE_MIXER, WIDGET_TYPE_PIN, WIDGET_TYPE_SELECTOR,
};
use crate::controller::codec::conn::decode;
use crate::controller::codec::hop::{exclusive, opens_input_amp, usable};
use crate::controller::codec::pincfg::{OutKind, PinConfig};
use crate::controller::codec::walk::walk;
use crate::controller::codec::widget::{Widget, MAX_CONN, MAX_WIDGETS};
use crate::sim::{start, SimCodec};

fn widget(ty: u32, extra: u32, n_conn: u8) -> Widget {
    Widget { wcaps: ty << 20 | extra, n_conn, ..Widget::empty(2) }
}

#[test]
fn a_pins_device_and_jack_are_their_own_fields() {
    // Location 0x01 sits in bit 24, just above the device field.
    assert_eq!(PinConfig(0x0121_1020).out_kind(), Some(OutKind::Headphone));
    let jack = |c: u32| PinConfig(c << 30).is_jack();
    assert_eq!([0, 1, 2, 3].map(jack), [true, false, false, true], "fixed is no jack");
}

#[test]
fn which_widgets_pick_one_input_and_which_open_an_input_amp() {
    let sel = |n| widget(WIDGET_TYPE_SELECTOR, 0, n);
    assert!(!exclusive(&sel(1)) && exclusive(&sel(2)) && exclusive(&widget(WIDGET_TYPE_PIN, 0, 2)));
    assert!(!exclusive(&widget(WIDGET_TYPE_MIXER, 0, 2)), "a mixer sums its inputs");
    assert!(!opens_input_amp(&widget(WIDGET_TYPE_PIN, WCAP_IN_AMP, 1)));
    assert!(opens_input_amp(&widget(WIDGET_TYPE_SELECTOR, WCAP_IN_AMP, 1)));
    assert!(
        usable(&sel(2), 1, None) && usable(&sel(2), 1, Some(1)) && !usable(&sel(2), 1, Some(0))
    );
}

#[test]
fn a_connection_list_ends_where_the_codec_stops_answering() {
    let mut out = [0u8; MAX_CONN];
    let n = decode(6, |i| (i == 0).then_some(0x0504_0302), &mut out);
    assert_eq!((n, &out[..4]), (4, &[2u8, 3, 4, 5][..]));
}

#[test]
fn the_walk_reads_no_further_than_the_cap_and_needs_an_audio_group() {
    let mut c = SimCodec::default();
    c.param(0, PARAM_SUBNODE_COUNT, 1 << 16 | 1);
    c.param(1, PARAM_FUNCTION_GROUP_TYPE, FUNCTION_GROUP_AUDIO);
    c.param(1, PARAM_SUBNODE_COUNT, 2 << 16 | 120);
    let s = start(vec![(0, c)]);
    assert!(walk(&mut s.link(), 0).unwrap().is_some());
    let most = s.sent().iter().map(|v| (v >> 20) & 0x7f).max().unwrap();
    assert_eq!(most, 1 + MAX_WIDGETS as u32, "the last widget asked about");
    let mut none = SimCodec::default();
    none.param(0, PARAM_SUBNODE_COUNT, 1 << 16 | 1);
    let s = start(vec![(0, none)]);
    assert!(walk(&mut s.link(), 0).unwrap().is_none());
}
