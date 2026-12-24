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

//! The mark on the lock screen's layer, run against a compositor that holds
//! it as server/trusted_band.rs runs it, over every short run of locking,
//! unlocking and prompts with every call answered, taken with no answer, or
//! lost: the wallpaper shows through only while the layer is marked, and no
//! mark is taken off while the screen is locked.

use crate::state::trusted_rule::{moves, Band, Removed, CHROME_Z, TRUSTED_Z};
use crate::state::veil::{ground, Mark, Picture};

/// How a call goes: answered taken, taken with no answer, or lost.
const WAYS: [u8; 3] = [0, 1, 2];

/// The compositor's layers of the chrome: whether its own band holds one,
/// and the trusted band's, with its mark.
#[derive(Clone, Copy)]
struct Compositor {
    own: bool,
    trusted: Option<bool>,
}

#[derive(Clone, Copy)]
struct Shell {
    band: Band,
    mark: Mark,
    locked: bool,
    prompt: bool,
}

/// server/trusted_band.rs sync, the calls made on `c`, each going `way`.
fn sync(s: &mut Shell, c: &mut Compositor, way: u8) {
    let want = s.locked || s.prompt;
    if let Some((place, _)) = moves(s.band.up, want) {
        if way < 2 {
            match place {
                TRUSTED_Z => c.trusted = Some(false),
                _ => c.own = true,
            }
        }
        if way != 0 {
            s.band = s.band.place_unsure();
            return;
        }
        (s.band, s.mark) = (Band::placed(want), Mark::Off);
    }
    if let Some(take) = s.band.take() {
        if way < 2 {
            match take {
                CHROME_Z => c.own = false,
                _ => c.trusted = None,
            }
        }
        s.band = s.band.taken(if way == 0 { Removed::Taken } else { Removed::Unanswered });
    }
    let Some(curtain) = s.mark.ask(s.locked, s.band.up) else { return };
    assert_eq!(curtain, s.locked, "a mark comes off only once the screen is unlocked");
    if way < 2 {
        c.trusted = Some(curtain);
    }
    s.mark = Mark::answered(curtain, way == 0);
}

/// What holds after every step.
fn held(s: &Shell, c: &Compositor) {
    if s.mark.lets_through(s.locked, true) {
        assert_eq!(c.trusted, Some(true), "let through only under the mark");
    }
    assert!(!s.mark.lets_through(s.locked, false), "opaque with no picture to show");
    assert!(s.locked || !s.mark.lets_through(s.locked, true));
}

fn run(s: Shell, c: Compositor, left: u32) {
    held(&s, &c);
    if left == 0 {
        // Answered from here on, it settles: locked it is let through, and
        // unlocked no mark is left anywhere.
        let (mut s, mut c) = (s, c);
        (0..3).for_each(|_| sync(&mut s, &mut c, 0));
        assert_eq!(s.mark.lets_through(s.locked, true), s.locked);
        assert!(s.locked || c.trusted != Some(true));
        return;
    }
    for (locked, prompt) in [(false, false), (true, false), (false, true), (true, true)] {
        for way in WAYS {
            let (mut s, mut c) = (Shell { locked, prompt, ..s }, c);
            held(&s, &c);
            sync(&mut s, &mut c, way);
            run(s, c, left - 1);
        }
    }
}

#[test]
fn the_picture_shows_through_only_a_layer_known_to_be_marked() {
    let s = Shell { band: Band::default(), mark: Mark::Off, locked: false, prompt: false };
    run(s, Compositor { own: true, trusted: None }, 5);
}

#[test]
fn the_ground_is_opaque_unless_it_lets_the_picture_through() {
    for bg in [0, 0x00F5_F5F5, 0xFF0A_0B0D, u32::MAX] {
        assert_eq!(ground(bg, false), 0xFF00_0000 | bg);
        let veil = ground(bg, true);
        assert_eq!(veil & 0x00FF_FFFF, bg & 0x00FF_FFFF);
        assert!((1..0xFF).contains(&(veil >> 24)));
    }
}

/// The wallpaper service there, gone and back while the screen is locked:
/// each change asks for one frame, and the ground of that frame is a veil
/// only while the service runs.
#[test]
fn the_ground_closes_when_the_wallpaper_service_goes_and_opens_when_it_is_back() {
    let mut p = Picture::default();
    // Port, whether that is a change, whether the picture shows through.
    let seen = [
        (0, false, false),
        (4340, true, true),
        (4340, false, true),
        (0, true, false),
        (0, false, false),
        (77, true, true),
        (78, false, true),
    ];
    for (port, changed, through) in seen {
        assert_eq!(p.look(port), changed, "port {port}");
        let shows = Mark::On.lets_through(true, p.there());
        assert_eq!(shows, through, "port {port}");
        assert_eq!(ground(0x0A_0B0D, shows) >> 24 == 0xFF, !through, "port {port}");
        assert!(!Mark::On.lets_through(false, p.there()), "not over a desktop");
    }
}
