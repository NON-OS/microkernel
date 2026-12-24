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

//! Any codec description, planned by the driver's own `plan`, and then any
//! run of serving passes: time going by, unsolicited responses coming, and
//! the codec answering each verb with any word or not at all. The jack is
//! read through the driver's own `jack::plugged` and `jack::apply` when its
//! own `JackSchedule` says, and followed as `jack_poll.rs` follows it. A
//! read comes only when the wait has run out or an event came, never once
//! the codec is lost, and the wait doubles 0.5 s at each unanswered read up
//! to 16 s; a read sends verbs only to the plan's sensing pin, and only a
//! change, or a switch cut short before, sends any to the outputs; after
//! every answered read each output pin was last set as `pin_ctl` gives for
//! the state the driver holds, the speakers off exactly while headphones
//! are in.

#![no_main]

extern crate alloc;

#[path = "../../../capsule_driver_hda/src/constants/mod.rs"]
mod constants;
#[path = "../../../capsule_driver_hda/src/error/mod.rs"]
mod error;
#[path = "../../../capsule_driver_hda/src/server/runner/jack_schedule.rs"]
mod jack_schedule;
#[path = "../../../capsule_driver_hda/src/controller"]
mod controller {
    mod compose;
    pub(crate) use compose::compose_verb;
    pub mod codec {
        pub mod assign;
        pub mod deepen;
        pub mod described;
        pub mod hop;
        pub mod jack;
        pub mod out_pins;
        pub mod path;
        pub mod pincfg;
        pub mod plan;
        pub mod search;
        pub mod widget;
    }
    /// The codec's side of the link: each verb takes the next five bytes,
    /// a flag whose low bit is no answer, then the word.
    pub mod verb {
        use crate::error::{HdaError, HdaResult};
        pub struct Link {
            pub answers: Vec<u8>,
            pub at: usize,
            pub sent: Vec<u32>,
        }
        impl Link {
            pub fn send(&mut self, cmd: u32) -> HdaResult<u32> {
                self.sent.push(cmd);
                let b = self.answers.get(self.at..self.at + 5).unwrap_or(&[1, 0, 0, 0, 0]);
                self.at += 5;
                if b[0] & 1 != 0 {
                    return Err(HdaError::VerbTimeout);
                }
                Ok(u32::from_le_bytes([b[1], b[2], b[3], b[4]]))
            }
        }
    }
}
pub(crate) use controller::codec;

mod codec_plan_model;

use codec::jack::{apply, pin_ctl, plugged};
use codec::pincfg::OutKind;
use codec::plan::{plan, Class};
use constants::{PINCAP_HP_DRV, VERB_SET_PIN_WIDGET_CONTROL};
use controller::verb::Link;
use jack_schedule::{JackSchedule, JackState, MAX_FAILS, POLL_MS};
use libfuzzer_sys::fuzz_target;

/// The node and verb of a command word (HDA 1.0a 7.1.2), and its payload.
fn parts(cmd: u32) -> (u8, u16, u8) {
    (((cmd >> 20) & 0x7f) as u8, ((cmd >> 8) & 0xfff) as u16, cmd as u8)
}

fuzz_target!(|data: &[u8]| {
    let Some((len, rest)) = data.split_first_chunk::<2>() else { return };
    let (desc, rest) = rest.split_at(usize::from(u16::from_le_bytes(*len)).min(rest.len()));
    let c = codec_plan_model::codec(desc);
    let Class::Analog(p) = plan(&c) else { return };
    let Some((&steps, answers)) = rest.split_first() else { return };
    let (steps, answers) = answers.split_at(usize::from(steps).min(answers.len()));
    let mut link = Link { answers: answers.to_vec(), at: 0, sent: Vec::new() };
    let sensing = p.sensing_headphone().filter(|_| p.has(OutKind::Speaker));
    let outputs: Vec<u8> = p.iter().map(|o| o.pin()).collect();
    let mut s = JackSchedule::new(0);
    let (mut now, mut events, mut held, mut torn) = (0u64, 0u32, false, false);
    let (mut last, mut seen_events, mut fails) = (0u64, 0u32, 0u32);
    let mut last_ctl: Vec<Option<u8>> = vec![None; outputs.len()];
    for &step in steps {
        now += u64::from(step >> 1) * 64;
        events += u32::from(step & 1);
        let interval = POLL_MS << fails.min(MAX_FAILS);
        let want = fails < MAX_FAILS && (now - last >= interval || events != seen_events);
        assert_eq!(s.interval(), interval);
        let due = s.due(now, events);
        assert_eq!(due, want, "a read at {now} ms, {fails} unanswered, last at {last}");
        if !due {
            assert_eq!(s.state() == JackState::Lost, fails >= MAX_FAILS);
            continue;
        }
        (last, seen_events) = (now, events);
        let from = link.sent.len();
        // jack_poll.rs `follow`.
        let ok = match plugged(&mut link, &c, &p) {
            Ok(now_in) if now_in == held && !torn => true,
            Ok(now_in) => {
                torn = apply(&mut link, &c, &p, now_in).is_err();
                if !torn {
                    held = now_in;
                }
                !torn
            }
            Err(_) => false,
        };
        s.answered(ok);
        fails = if ok { 0 } else { fails + 1 };
        for &cmd in &link.sent[from..] {
            let (node, verb, payload) = parts(cmd);
            if verb == VERB_SET_PIN_WIDGET_CONTROL {
                let i = outputs.iter().position(|&o| o == node).expect("a pin no output has");
                last_ctl[i] = Some(payload);
            } else {
                assert_eq!(Some(node), sensing, "verb {verb:#x} to node {node}");
            }
        }
        if ok {
            for (o, ctl) in p.iter().zip(&last_ctl) {
                let drive = c.get(o.pin()).is_some_and(|w| w.pin_caps & PINCAP_HP_DRV != 0);
                if held || ctl.is_some() {
                    assert_eq!(*ctl, Some(pin_ctl(o.kind, drive, held)), "pin {}", o.pin());
                }
                if o.kind == OutKind::Speaker && held {
                    assert_eq!(*ctl, Some(0), "a speaker on with headphones in");
                }
            }
        }
    }
});
