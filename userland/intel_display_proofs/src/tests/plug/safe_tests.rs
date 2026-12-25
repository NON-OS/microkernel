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

//! A monitor whose EDID is broken, silent past a second, or lists only modes no plane can
//! show is lit for the safe monitor: 1024x768 offered and wanted, STATE
//! saying SAFE_MODE, the size before refused. A mode no monitor lists is
//! refused with the picture left as it was, and a monitor silent only a
//! moment is still read as itself.

use nonos_gfx_serve::Display;
use nonos_gfx_wire::body::mode::PREFERRED;
use nonos_gfx_wire::body::state::{LOST, SAFE_MODE, SCANNING_OUT};
use nonos_gfx_wire::errno::EINVAL;
use nonos_gfx_wire::Mode;

use super::plug_rig::{settle, watched, with_shadow};
use crate::display::{Plug, SAFE_SIZE, UNREAD_POLLS};
use crate::engine::aux_regs::Ddi;
use crate::engine::pipe::Pipe;
use crate::model::sink::{sink, Sink};
use crate::tests::dp_rig::Model;
use crate::tests::edid_blob::{edid_1080p, edid_1080p_and_xga};
use crate::tests::wire_rig::{h0, Rig};

/// A monitor pulled, then `next` plugged in its place and polled until it
/// is back or `polls` have passed.
fn swap(d: &mut Rig, model: &Model, next: Sink, polls: u8) {
    model.borrow_mut().pull();
    settle(d);
    model.borrow_mut().plug_in(Ddi::B, next);
    for _ in 0..polls {
        d.poll_plugs();
    }
}

fn broken() -> Vec<u8> {
    let mut b = edid_1080p((600, 340));
    b[127] = b[127].wrapping_add(1);
    b
}

/// The 1080p monitor's EDID with its one timing narrower than any plane
/// shows: 320 wide, the blank as before.
fn too_narrow() -> Vec<u8> {
    let mut b = edid_1080p((600, 340));
    (b[56], b[58]) = (320u32 as u8, (320u32 >> 8 << 4 | 280 >> 8) as u8);
    let sum = b[..127].iter().fold(0u8, |a, &v| a.wrapping_add(v));
    b[127] = sum.wrapping_neg();
    b
}

fn modes_of(d: &Rig) -> Vec<Mode> {
    let mut out = [Mode::default(); 8];
    let n = d.modes(0, &mut out).unwrap();
    out[..n].to_vec()
}

fn lit_safe(d: &mut Rig, model: &Model) {
    assert_eq!(h0(d).plug, Plug::Back);
    let st = d.state(0).unwrap();
    assert_eq!(st.flags, LOST | SAFE_MODE);
    assert_eq!((st.hint_width, st.hint_height), SAFE_SIZE, "the safe size wanted");
    with_shadow(1920, 1080, |s| assert_eq!(d.set_mode(0, 1920, 1080, s), Err(EINVAL)));
    assert_eq!(d.state(0).unwrap().flags, LOST | SAFE_MODE, "still dark, still safe");
    let m = modes_of(d);
    assert!(m.iter().any(|m| (m.width, m.height) == SAFE_SIZE && m.flags & PREFERRED != 0));
    assert!(m.iter().any(|m| (m.width, m.height) == (640, 480)), "{m:?}");
    with_shadow(1024, 768, |s| assert_eq!(d.set_mode(0, 1024, 768, s), Ok(())));
    let st = d.state(0).unwrap();
    assert_eq!(st.flags, SCANNING_OUT | SAFE_MODE);
    assert_eq!((st.width, st.height, st.hint_width), (1024, 768, 0), "lit, nothing wanted");
    assert_eq!(model.borrow_mut().pixel(Pipe::B, 1023, 767), Some(0x7777_7777));
}

#[test]
fn a_monitor_whose_edid_is_broken_is_lit_in_a_safe_mode() {
    let (mut d, model, _) = watched();
    swap(&mut d, &model, sink(broken()), 2);
    assert_eq!(h0(&d).plug, Plug::Out, "waited for a while first");
    for _ in 1..UNREAD_POLLS {
        d.poll_plugs();
    }
    lit_safe(&mut d, &model);
}

#[test]
fn a_monitor_with_no_edid_at_all_is_lit_in_a_safe_mode() {
    let (mut d, model, _) = watched();
    // Every byte read 0xFF, as a DDC bus with nothing on it reads.
    swap(&mut d, &model, sink(Vec::new()), UNREAD_POLLS + 1);
    lit_safe(&mut d, &model);
}

#[test]
fn a_monitor_listing_only_modes_no_plane_shows_is_lit_in_a_safe_mode() {
    let (mut d, model, _) = watched();
    swap(&mut d, &model, sink(too_narrow()), 2);
    lit_safe(&mut d, &model);
}

#[test]
fn a_monitor_silent_only_a_moment_is_read_as_itself() {
    let (mut d, model, _) = watched();
    let slow = sink(edid_1080p_and_xga((520, 290)));
    slow.borrow_mut().nack = true;
    swap(&mut d, &model, slow.clone(), UNREAD_POLLS - 1);
    assert_eq!(h0(&d).plug, Plug::Out);
    slow.borrow_mut().nack = false;
    d.poll_plugs();
    assert_eq!(h0(&d).plug, Plug::Back);
    assert_eq!(d.state(0).unwrap().flags, LOST, "its own EDID: not safe");
}

#[test]
fn the_monitor_after_a_safe_one_is_its_own_again() {
    let (mut d, model, _) = watched();
    swap(&mut d, &model, sink(broken()), UNREAD_POLLS + 1);
    lit_safe(&mut d, &model);
    swap(&mut d, &model, sink(edid_1080p_and_xga((520, 290))), 2);
    let st = d.state(0).unwrap();
    assert_eq!((st.flags, st.hint_width), (LOST, 0), "no longer safe");
    with_shadow(1024, 768, |s| assert_eq!(d.set_mode(0, 1024, 768, s), Ok(())));
    with_shadow(1920, 1080, |s| assert_eq!(d.set_mode(0, 1920, 1080, s), Ok(())));
    assert_eq!(d.state(0).unwrap().flags, SCANNING_OUT);
}

#[test]
fn a_mode_no_monitor_lists_is_refused_and_the_picture_stays() {
    let (mut d, model, _) = watched();
    let shown = model.borrow_mut().pixel(Pipe::B, 1919, 1079);
    for (w, h) in [(0, 0), (1, 1), (1920, 0), (100_000, 100_000), (8192, 4096), (1366, 768)] {
        with_shadow(w.min(64), h.min(64), |s| assert_eq!(d.set_mode(0, w, h, s), Err(EINVAL)));
        let st = d.state(0).unwrap();
        assert_eq!((st.flags, st.width, st.height), (SCANNING_OUT, 1920, 1080), "{w}x{h}");
    }
    assert_eq!(model.borrow_mut().pixel(Pipe::B, 1919, 1079), shown, "the same picture");
}
