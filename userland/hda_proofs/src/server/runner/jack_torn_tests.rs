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

//! A headphone switch cut short, the speakers set off and the headphone
//! pin's verb then unanswered, is made again at the next read that answers:
//! with the headphones out again by then, the speakers come back on rather
//! than stay off with nothing plugged in.

use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use super::jack_poll::JackPoll;
use super::serving::{playing, Playing};
use crate::constants::{PIN_OUT_ENABLE, VERB_SET_PIN_WIDGET_CONTROL};
use crate::controller::codec::pincfg::OutKind;

/// The last pin control the codec was sent for `pin`.
fn last_ctl(p: &Playing, pin: u8) -> Option<u8> {
    let set = |c: &&u32| (*c >> 20) as u8 & 0x7f == pin && (*c >> 8) & 0xfff == 0x707;
    p.b.sim.sent().iter().rev().find(set).map(|c| *c as u8)
}

fn poll_until(p: &mut Playing, jack: &mut JackPoll, done: impl Fn(&Playing) -> bool) {
    let end = Instant::now() + Duration::from_millis(5_000);
    while Instant::now() < end && !done(p) {
        jack.poll(&mut p.d);
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn a_switch_cut_short_is_made_again_and_the_speakers_come_back() {
    let mut p = playing();
    let pin = |k| p.d.plan.iter().find(|o| o.kind == k).map(|o| o.pin()).expect("an output");
    let (speaker, phones) = (pin(OutKind::Speaker), pin(OutKind::Headphone));
    let cad = p.d.codec.cad;
    p.b.sim.unanswered.lock().unwrap().push((cad, phones, VERB_SET_PIN_WIDGET_CONTROL));
    p.b.sim.plugged.store(true, Ordering::Release);
    let mut jack = JackPoll::new();
    poll_until(&mut p, &mut jack, |p| last_ctl(p, speaker) == Some(0));
    assert_eq!(last_ctl(&p, speaker), Some(0), "the speakers set off");
    assert!(!p.d.status.plugged, "a switch cut short is not taken as made");
    p.b.sim.plugged.store(false, Ordering::Release);
    poll_until(&mut p, &mut jack, |p| last_ctl(p, speaker) == Some(PIN_OUT_ENABLE));
    assert_eq!(last_ctl(&p, speaker), Some(PIN_OUT_ENABLE), "the speakers left off");
    assert!(!p.d.status.plugged);
    assert!(p.b.sim.unanswered.lock().unwrap().is_empty(), "the verb was asked");
}
