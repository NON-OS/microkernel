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

//! Any answers a codec gives to the verbs the driver's own `walk` sends,
//! one after another until they run out or over again for ever, as from a
//! part that stops answering part way or whose firmware did not load.
//! Nothing panics; the walk ends after a bounded number of verbs and asks
//! about no more widgets than it keeps, so no codec makes a boot seem to
//! stop; every widget it records has an address a verb can name, in the
//! order the codec numbered them; each connection list is the codec's
//! answers expanded as the specification reads them, cut at what the
//! driver keeps; a pin's configuration, a converter's formats and each
//! amp are the codec's own answers, or the function group's where the
//! widget does not override them; and `plan` gives the same answer twice
//! over whatever was read.

#![no_main]
#![allow(dead_code, unused_imports)]

extern crate alloc;

#[path = "../../../capsule_driver_hda/src/constants/mod.rs"]
mod constants;
#[path = "../../../capsule_driver_hda/src/error/mod.rs"]
mod error;
#[path = "../../../capsule_driver_hda/src/controller"]
mod controller {
    mod compose;
    pub(crate) use compose::compose_verb;
    pub mod codec {
        pub mod assign;
        pub mod conn;
        pub mod deepen;
        pub mod described;
        pub mod hop;
        pub mod out_pins;
        pub mod path;
        pub mod pincfg;
        pub mod plan;
        pub mod search;
        pub mod walk;
        pub mod walk_afg;
        pub mod walk_widget;
        pub mod widget;
    }
    /// The codec's side of the link: each verb takes the next four bytes
    /// as its answer. Once they run out the codec stops answering, or,
    /// with `again`, starts over, as a part whose firmware did not load
    /// answers the same words for as long as it is asked.
    pub mod verb {
        use crate::error::{HdaError, HdaResult};

        pub struct Link {
            pub answers: Vec<u8>,
            pub again: bool,
            pub sent: Vec<(u32, u32)>,
        }

        impl Link {
            pub fn send(&mut self, cmd: u32) -> HdaResult<u32> {
                let words = self.answers.len() / 4;
                let mut at = self.sent.len();
                if self.again && words > 0 {
                    at %= words;
                }
                let Some(b) = self.answers.get(at * 4..at * 4 + 4) else {
                    return Err(HdaError::VerbTimeout);
                };
                let a = u32::from_le_bytes([b[0], b[1], b[2], b[3]]);
                self.sent.push((cmd, a));
                Ok(a)
            }
        }
    }
}

use constants::{
    PARAM_AMP_IN_CAP, PARAM_AMP_OUT_CAP, PARAM_AUDIO_WIDGET_CAP, PARAM_CONNLIST_LEN, PARAM_PCM,
    PARAM_VENDOR_ID, VERB_GET_CONFIG_DEFAULT, VERB_GET_CONNECT_LIST, VERB_GET_PARAMETER,
    VERB_GET_SUBSYSTEM_ID, WCAP_AMP_OVRD, WCAP_CONN_LIST, WCAP_FORMAT_OVRD, WIDGET_TYPE_DAC,
    WIDGET_TYPE_PIN,
};
use controller::codec::walk::walk;
use controller::codec::walk_afg::FG_CAP;
use controller::codec::widget::{Widget, MAX_CONN, MAX_WIDGETS};
use controller::compose_verb;
use controller::verb::Link;
use libfuzzer_sys::fuzz_target;

/// Verbs for the codec and its function group, then for one widget: its
/// caps, two amps, the list length, a word per two long entries of at
/// most 127, and a pin's two reads.
const CODEC_VERBS: usize = 1 + 1 + FG_CAP as usize + 5 + 1;
const WIDGET_VERBS: usize = 1 + 2 + 1 + 64 + 2;

/// The answer to the last `cmd` sent: a codec may name its function
/// group's node as a widget too, and a widget's reads come after the
/// group's.
fn answer(sent: &[(u32, u32)], cmd: u32) -> Option<u32> {
    sent.iter().rfind(|&&(c, _)| c == cmd).map(|&(_, a)| a)
}

fn param(sent: &[(u32, u32)], cad: u8, nid: u8, p: u16) -> Option<u32> {
    answer(sent, compose_verb(cad, nid, VERB_GET_PARAMETER, p))
}

/// A connection list as HDA 1.0a 7.3.3.3 reads it: short or long entries
/// by bit 7 of the length, a set top bit naming every node from the entry
/// before it to this one, a node no verb can name kept as 0.
fn expand(sent: &[(u32, u32)], cad: u8, nid: u8, len_param: u32) -> Vec<u8> {
    let long = len_param & 0x80 != 0;
    let (per, bits) = if long { (2u32, 16u32) } else { (4, 8) };
    let mut out = Vec::new();
    let mut prev = None;
    for i in 0..(len_param & 0x7f) {
        let Some(word) =
            answer(sent, compose_verb(cad, nid, VERB_GET_CONNECT_LIST, (i - i % per) as u16))
        else {
            break;
        };
        let e = (word >> ((i % per) * bits)) & ((1 << bits) - 1);
        let node = e & ((1 << (bits - 1)) - 1);
        let named = |v: u32| if v > 0x7f { 0 } else { v as u8 };
        if e >> (bits - 1) != 0 {
            if let Some(p) = prev {
                out.extend((p + 1..=node).map(named));
            }
        } else {
            out.push(named(node));
        }
        prev = Some(node);
    }
    out.truncate(MAX_CONN);
    out
}

fn as_read(w: &Widget, sent: &[(u32, u32)], cad: u8, afg: (u32, u32, u32)) {
    let nid = w.nid;
    assert_eq!(Some(w.wcaps), param(sent, cad, nid, PARAM_AUDIO_WIDGET_CAP));
    let (amp_in, amp_out) = if w.wcaps & WCAP_AMP_OVRD == 0 {
        (afg.0, afg.1)
    } else {
        let own = |on: bool, p| if on { param(sent, cad, nid, p).unwrap() } else { 0 };
        (own(w.has_in_amp(), PARAM_AMP_IN_CAP), own(w.has_out_amp(), PARAM_AMP_OUT_CAP))
    };
    assert_eq!((w.amp_in, w.amp_out), (amp_in, amp_out), "amps of {nid:#x}");
    let list = match w.wcaps & WCAP_CONN_LIST {
        0 => Vec::new(),
        _ => expand(sent, cad, nid, param(sent, cad, nid, PARAM_CONNLIST_LEN).unwrap()),
    };
    assert_eq!(w.connections(), &list[..], "connections of {nid:#x}");
    assert!(w.connections().iter().all(|&c| c <= 0x7f));
    match w.ty() {
        WIDGET_TYPE_PIN => {
            let cfg = answer(sent, compose_verb(cad, nid, VERB_GET_CONFIG_DEFAULT, 0));
            assert_eq!(Some(w.pin_cfg.0), cfg, "configuration of pin {nid:#x}");
        }
        WIDGET_TYPE_DAC if w.wcaps & WCAP_FORMAT_OVRD != 0 => {
            assert_eq!(Some(w.pcm), param(sent, cad, nid, PARAM_PCM), "formats of {nid:#x}");
        }
        WIDGET_TYPE_DAC => assert_eq!(w.pcm, afg.2, "formats of {nid:#x}"),
        _ => {}
    }
}

fuzz_target!(|data: &[u8]| {
    let Some((&first, answers)) = data.split_first() else { return };
    let (cad, again) = (first & 0x0f, first & 0x10 != 0);
    let mut link = Link { answers: answers.to_vec(), again, sent: Vec::new() };
    let walked = walk(&mut link, cad);
    let sent = &link.sent[..];
    assert!(sent.len() <= CODEC_VERBS + MAX_WIDGETS * WIDGET_VERBS, "{} verbs", sent.len());
    let caps = compose_verb(0, 0, VERB_GET_PARAMETER, PARAM_AUDIO_WIDGET_CAP);
    let asked = sent.iter().filter(|&&(v, _)| v & 0x000f_ffff == caps).count();
    assert!(asked <= MAX_WIDGETS, "{asked} widgets asked about");
    assert!(sent.iter().all(|&(c, _)| (c >> 28) as u8 == cad), "a verb to another codec");
    let Ok(Some(c)) = walked else { return };
    assert!(c.n <= MAX_WIDGETS && c.afg <= 0x7f);
    // In the order `walk` reads them: the vendor first; after the group's
    // subsystem its GPIO count, input amp, output amp and formats.
    assert_eq!(sent[0], (compose_verb(cad, 0, VERB_GET_PARAMETER, PARAM_VENDOR_ID), c.vendor_id));
    let sub =
        sent.iter().position(|&(v, _)| v == compose_verb(cad, c.afg, VERB_GET_SUBSYSTEM_ID, 0));
    let sub = sub.expect("the group's subsystem was read");
    assert_eq!(sent[sub].1, c.subsystem_id);
    let afg = (sent[sub + 2].1, sent[sub + 3].1, sent[sub + 4].1);
    let mut last = None;
    for w in c.all() {
        assert!(w.nid <= 0x7f && Some(w.nid) > last, "widget {:#x} after {last:?}", w.nid);
        last = Some(w.nid);
        as_read(w, sent, cad, afg);
    }
    let class = controller::codec::plan::plan(&c);
    assert_eq!(class, controller::codec::plan::plan(&c), "the same codec planned twice");
});
