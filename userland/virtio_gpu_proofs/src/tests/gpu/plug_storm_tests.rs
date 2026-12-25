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

//! The host turns a display off and on twenty times quickly, some of them
//! before the driver looks: the primary ends shown whole, one surface on
//! the host and nothing in limbo. A size no screen has, asked by the host,
//! is never offered as a mode, a MODE_SET to it is refused, and the
//! picture stays.

use nonos_gfx_wire::body::mode::Mode;
use nonos_gfx_wire::body::state::{LOST, SCANNING_OUT};
use nonos_gfx_wire::errno::EINVAL;
use nonos_gfx_wire::ops;

use super::ask::{ask, words};
use super::kit::{backed_live, draw, raise, shown, state};
use super::rig::{rig, Rig};
use crate::display::gpu::GRANT_BYTES;
use crate::display::modes::modes;
use crate::tests::host::words::PANEL;

const PX: u32 = 0x0013_5799;

#[test]
fn twenty_quick_offs_and_ons_end_showing_the_primary_whole() {
    let mut r = rig();
    draw(&mut r, 0, PX);
    for i in 0..20 {
        raise(&mut r, 0, (0, 0));
        // Every third turned on again before the driver reads the event.
        if i % 3 != 0 {
            assert!(r.d.server.display.events(), "{i}: off is a change");
            assert_eq!(state(&mut r, 0).flags, 0, "{i}: dark");
        }
        raise(&mut r, 0, PANEL);
        let moved = r.d.server.display.events();
        assert_eq!(moved, i % 3 != 0, "{i}: on again is a change only after off");
        let flags = state(&mut r, 0).flags;
        assert!(flags & SCANNING_OUT != 0 || flags == LOST, "{i}: {flags:#x}");
        assert_eq!(state(&mut r, 0).flags, SCANNING_OUT, "{i}: scanning out");
    }
    let px = shown(&r, 0).expect("shown");
    assert!(px.len() == 640 * 480 && px.iter().all(|&p| p == PX), "the primary whole");
    assert_eq!(r.host.borrow().res.len(), 1, "one surface on the host");
    assert!(r.d.server.display.limbo.is_empty() && backed_live(&r));
}

fn offered(r: &mut Rig) -> Vec<(u32, u32)> {
    let mut out = [Mode::default(); 16];
    let n = modes(&r.d.server.display, 0, &mut out);
    out[..n].iter().map(|m| (m.width, m.height)).collect()
}

#[test]
fn a_size_no_screen_has_is_never_offered_or_set_and_the_picture_stays() {
    let mut r = rig();
    draw(&mut r, 0, PX);
    for size in [(100_000, 100_000), (1, 1), (100_000, 1), (65_535, 65_535)] {
        raise(&mut r, 0, size);
        r.d.server.display.events();
        let listed = offered(&mut r);
        assert!(listed.contains(&(640, 480)), "{size:?}: the size shown still offered");
        if size.0 as u64 * size.1 as u64 * 4 > GRANT_BYTES {
            assert!(!listed.contains(&size), "{size:?}: past a grant, not offered");
        }
        let (rc, _) = ask(&mut r, ops::MODE_SET, 0, &words(&[size.0, size.1]));
        assert_eq!(rc, EINVAL, "{size:?}: refused");
        assert_eq!(state(&mut r, 0).flags, SCANNING_OUT, "{size:?}: still lit");
        let px = shown(&r, 0).expect("shown");
        assert!(px.len() == 640 * 480 && px.iter().all(|&p| p == PX), "{size:?}: whole");
    }
    raise(&mut r, 0, PANEL);
    r.d.server.display.events();
    assert_eq!(state(&mut r, 0).flags, SCANNING_OUT);
    assert_eq!(r.host.borrow().res.len(), 1, "nothing made for a size refused");
}
