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

//! Pulled and plugged back twenty times quickly, bounces among them: the
//! output ends lit and showing the picture whole, each change told, and
//! nothing touched while it is dark.

use nonos_gfx_serve::Display;
use nonos_gfx_wire::body::state::{LOST, SCANNING_OUT};

use super::plug_rig::{settle, watched, with_shadow};
use crate::display::Plug;
use crate::engine::aux_regs::Ddi;
use crate::engine::pipe::Pipe;
use crate::tests::wire_rig::h0;

#[test]
fn twenty_quick_pulls_and_replugs_end_lit_and_whole() {
    let (mut d, model, sink) = watched();
    let mut generation = d.state(0).unwrap().generation;
    for i in 0..20 {
        model.borrow_mut().pull();
        // Every third a bounce shorter than two polls, the rest settled.
        match i % 3 {
            0 => drop(d.poll_plugs()),
            _ => settle(&mut d),
        }
        model.borrow_mut().plug_in(Ddi::B, sink.clone());
        settle(&mut d);
        let st = d.state(0).unwrap();
        assert!(st.generation != generation || i % 3 == 0, "{i}: a change is told");
        generation = st.generation;
        if h0(&d).plug == Plug::Back {
            assert_eq!(st.flags, LOST, "{i}: back, lost until lit");
            with_shadow(1920, 1080, |s| assert_eq!(d.set_mode(0, 1920, 1080, s), Ok(())));
        }
        assert_eq!(h0(&d).plug, Plug::In, "{i}: lit");
        assert_eq!(d.state(0).unwrap().flags & SCANNING_OUT, SCANNING_OUT, "{i}");
    }
    assert_eq!(d.state(0).unwrap().flags, SCANNING_OUT);
    assert_eq!(model.borrow_mut().pixel(Pipe::B, 9, 9), Some(0x7777_7777));
    assert_eq!(model.borrow_mut().pixel(Pipe::B, 1919, 1079), Some(0x7777_7777));
}

#[test]
fn pulled_twenty_times_without_a_mode_set_stays_dark_and_answers() {
    let (mut d, model, sink) = watched();
    for i in 0..20 {
        model.borrow_mut().pull();
        settle(&mut d);
        assert_eq!((h0(&d).plug, d.state(0).unwrap().flags), (Plug::Out, 0), "{i}");
        model.borrow_mut().plug_in(Ddi::B, sink.clone());
        settle(&mut d);
        assert_eq!(d.state(0).unwrap().flags, LOST, "{i}: back each time");
    }
    with_shadow(1920, 1080, |s| assert_eq!(d.set_mode(0, 1920, 1080, s), Ok(())));
    assert_eq!(d.state(0).unwrap().flags, SCANNING_OUT, "lit by the one mode set");
}
