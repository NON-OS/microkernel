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

//! A codec description built from fuzz bytes, seven to a widget, the way
//! the walk records one: types, caps and pin configurations drawn so that
//! pins, mixers, selectors and DACs that play 48 kHz 16-bit are common,
//! and connection lists that name widgets of the same codec, or none.

use crate::codec::pincfg::PinConfig;
use crate::codec::widget::{Codec, Widget, MAX_CONN, MAX_WIDGETS};
use crate::constants::{PCM_BITS_16, PCM_RATE_48K, PINCAP_DP, PINCAP_HDMI, PINCAP_OUT};
use crate::constants::{PINCAP_PRES_DETECT, WCAP_DIGITAL, WCAP_IN_AMP, WCAP_OUT_AMP};

/// The first widget's node id; the rest follow it.
const FIRST: u8 = 2;

pub fn codec(data: &[u8]) -> Codec {
    let mut c = Codec::new(0);
    let Some((&n, rest)) = data.split_first() else { return c };
    let n = usize::from(n) % (MAX_WIDGETS / 3).min(rest.len() / 7 + 1);
    for (i, b) in rest.chunks_exact(7).take(n).enumerate() {
        c.push(widget(FIRST + i as u8, b, n as u8));
    }
    c
}

fn widget(nid: u8, b: &[u8], n: u8) -> Widget {
    let [t, caps, cfg, nconn, c0, c1, c2] = b.try_into().unwrap();
    let ty = [0, 2, 3, 4, 4, 2, 0, u32::from(t >> 3 & 0xf)][usize::from(t % 8)];
    let mut w = Widget::empty(nid);
    let bit = |on: bool, b: u32| if on { b } else { 0 };
    w.wcaps = ty << 20
        | bit(t & 0x80 != 0, WCAP_DIGITAL)
        | bit(caps & 1 != 0, WCAP_IN_AMP)
        | bit(caps & 2 != 0, WCAP_OUT_AMP);
    w.pcm = if caps & 4 == 0 { PCM_RATE_48K | PCM_BITS_16 } else { u32::from(caps) << 9 };
    w.pin_caps = bit(caps & 8 == 0, PINCAP_OUT)
        | bit(caps & 16 != 0, PINCAP_PRES_DETECT)
        | bit(caps & 32 != 0, PINCAP_HDMI)
        | bit(caps & 64 != 0, PINCAP_DP);
    let dev = [1, 2, 0, u32::from(cfg >> 2 & 0xf)][usize::from(cfg % 4)];
    let misc = bit(cfg & 0x20 != 0, 1 << 8);
    w.pin_cfg = PinConfig(u32::from(cfg >> 6) << 30 | dev << 20 | misc | u32::from(nconn & 0x70));
    let picks = [c0, c1, c2];
    w.n_conn = if nconn & 0x80 != 0 { MAX_CONN as u8 } else { nconn % 4 };
    for k in 0..usize::from(w.n_conn) {
        let p = picks[k % 3].wrapping_add(k as u8 / 3);
        w.conn[k] = if p == 0xff || n == 0 { 0 } else { FIRST + p % n };
    }
    w
}
