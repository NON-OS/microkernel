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

//! The lock screen over a desktop that goes on drawing: what is composed
//! under it is the picture of the wallpaper service and nothing else, at
//! every opacity the lock screen is drawn with.

use crate::attach::AttachCache;
use crate::damage::{DamageAccumulator, Rect};
use crate::frame_pacer::canvas_copy::capture;
use crate::frame_pacer::compose::{compose, Scene, BACKGROUND_ARGB};
use crate::hidden::hidden;
use crate::scene::{Layer, SceneTable};
use crate::state::curtain_rule::{may_mark, WALLPAPER_Z};
use crate::tests::trusted::trusted_mem::{surface, Mem};
use crate::trusted_rule::{may_submit, TRUSTED_Z};

const W: u32 = 12;
const H: u32 = 8;
const WHOLE: Rect = Rect { x: 0, y: 0, width: W, height: H };

const WALLPAPER: u32 = 5;
const SHELL: u32 = 7;
const PICTURE: u32 = 0xFF80_4020;
/// The ground of the lock screen, two thirds of it opaque.
const DIM: u32 = 0xA900_0000;
/// The shell's chrome band: its menus, tooltips, notices and dock.
const CHROME_Z: u32 = 3_000_000;
/// The handle of the lock screen, and of the first layer under it.
const LOCK: u64 = 100;
const UNDER: u64 = 2;

/// What is under the lock screen beside the picture, as owner and band: a
/// window at the bottom with the picture, the shell's icons, two windows,
/// a layer of the wallpaper service that is not the picture, the shell's
/// chrome, and the last band under the trusted one.
const OTHERS: [(u32, u32); 7] = [
    (41, WALLPAPER_Z),
    (SHELL, 1),
    (40, 2),
    (42, 2),
    (WALLPAPER, 5),
    (SHELL, CHROME_Z),
    (43, TRUSTED_Z - 1),
];

struct Desk {
    mem: Mem,
    scene: SceneTable,
}

fn layer(owner_pid: u32, surface_handle: u64, z: u32, curtain: bool) -> Layer {
    let at = Layer { width: W, height: H, in_use: true, ..Layer::default() };
    Layer { owner_pid, surface_handle, z, curtain, ..at }
}

/// The picture, each of OTHERS filled with `windows`, a window named by its
/// handle as the window manager places them, and the shell's lock screen.
fn desk(windows: u32, lock: u32, curtain: bool) -> Desk {
    let mut d = Desk { mem: Mem::default(), scene: SceneTable::new() };
    let mut put = |l: Layer, px: u32, keyed: bool| {
        d.mem.0.insert(l.surface_handle, (vec![px; (W * H) as usize], W, H));
        match keyed {
            true => _ = d.scene.submit_keyed(Layer { window_id: 9, ..l }, None).unwrap(),
            false => d.scene.submit(l).unwrap(),
        }
    };
    put(layer(WALLPAPER, 1, WALLPAPER_Z, false), PICTURE, false);
    for (h, (owner, z)) in (UNDER..).zip(OTHERS) {
        put(layer(owner, h, z, false), windows, false);
    }
    put(layer(44, 50, 3, false), windows, true);
    put(layer(SHELL, LOCK, TRUSTED_Z, curtain), lock, false);
    d
}

impl Desk {
    fn frame(&mut self, ceiling: u32, wallpaper: Option<u32>) -> Vec<u32> {
        let mut px = vec![0u32; (W * H) as usize];
        let (mut attach, mut damage) = (AttachCache::new(), DamageAccumulator::new());
        let (attach, damage) = (&mut attach, &mut damage);
        let (scene, kernel) = (&mut self.scene, &mut self.mem);
        let s = Scene { scene, attach, kernel, damage, ceiling, wallpaper };
        let dst = surface(&mut px, W, H);
        match ceiling {
            u32::MAX => compose(dst, WHOLE, s, None),
            _ => _ = capture(dst, (W, H), s),
        }
        px
    }

    fn screen(&mut self, wallpaper: Option<u32>) -> Vec<u32> {
        self.frame(u32::MAX, wallpaper)
    }
}

/// The lock screen over `under`, worked out apart from the blitter, within
/// one step of a channel.
fn dimmed(px: u32, under: u32) -> bool {
    let a = DIM >> 24;
    [16, 8, 0].iter().all(|s| {
        let want = ((under >> s) & 0xFF) * (255 - a) / 255;
        want.abs_diff((px >> s) & 0xFF) <= 1
    })
}

#[test]
fn no_window_menu_notice_or_tooltip_shows_through_and_the_picture_does() {
    let mut seen = Vec::new();
    for windows in [0xFFFF_FFFF, 0xFF00_0000, 0xFF30_A040, 0x8040_4040] {
        let got = desk(windows, DIM, true).screen(Some(WALLPAPER));
        assert!(got.iter().all(|&p| dimmed(p, PICTURE)), "{:#x}", got[0]);
        seen.push(got);
    }
    assert!(seen.windows(2).all(|w| w[0] == w[1]), "what a window draws changes nothing");
}

#[test]
fn without_the_mark_the_windows_are_composed_as_ever() {
    let got = desk(0xFFFF_FFFF, DIM, false).screen(Some(WALLPAPER));
    assert!(got.iter().all(|&p| dimmed(p, 0xFFFF_FFFF)), "{:#x}", got[0]);
}

/// The service died while the screen was locked, its layer gone or not yet,
/// or another process has its place: one plain ground, never a window.
#[test]
fn with_no_wallpaper_service_the_ground_is_plain() {
    for (wallpaper, gone) in [(None, false), (None, true), (Some(0), false), (Some(99), false)] {
        let mut d = desk(0xFFFF_FFFF, DIM, true);
        if gone {
            d.mem.0.remove(&1);
        }
        let got = d.screen(wallpaper);
        assert!(got.iter().all(|&p| dimmed(p, BACKGROUND_ARGB)), "{:#x}", got[0]);
    }
}

#[test]
fn a_lock_screen_whose_pixels_are_not_there_still_shuts_the_windows_out() {
    let mut d = desk(0xFFFF_FFFF, DIM, true);
    d.mem.0.remove(&LOCK);
    assert!(d.screen(Some(WALLPAPER)).iter().all(|&p| p == PICTURE));
}

#[test]
fn a_screenshot_of_a_locked_screen_holds_the_picture_alone() {
    let mut d = desk(0xFFFF_FFFF, DIM, true);
    assert!(d.frame(TRUSTED_Z, Some(WALLPAPER)).iter().all(|&p| p == PICTURE));
    assert!(d.frame(TRUSTED_Z, None).iter().all(|&p| p == BACKGROUND_ARGB));
}

#[test]
fn a_window_that_goes_on_drawing_under_it_asks_for_no_frame() {
    for curtain in [true, false] {
        let d = desk(0xFFFF_FFFF, DIM, curtain);
        let on = |h: u64| d.scene.layers().find(|l| l.surface_handle == h).unwrap();
        // Those over the bottom band; what is in it is told by its owner
        // when the frame is composed.
        for h in UNDER + 1..UNDER + OTHERS.len() as u64 {
            assert_eq!(hidden(d.scene.layers(), on(h), WHOLE), curtain, "layer {h}");
        }
        assert!(!hidden(d.scene.layers(), on(1), WHOLE), "the picture may change");
        assert!(!hidden(d.scene.layers(), on(LOCK), WHOLE), "the clock ticks");
    }
}

#[test]
fn placed_again_without_the_mark_the_windows_are_back() {
    let mut d = desk(0xFFFF_FFFF, 0, true);
    d.scene.submit(layer(SHELL, LOCK, TRUSTED_Z, false)).unwrap();
    assert!(d.screen(Some(WALLPAPER)).iter().all(|&p| p == 0xFFFF_FFFF));
}

/// The mark is taken in the trusted band alone, and only the shell may
/// place a layer there; one that reached the scene in another band is not
/// read, or a window could shut every other out.
#[test]
fn only_the_shell_can_mark_a_layer() {
    let shell = [Some(SHELL)];
    for z in [0, 1, 2, CHROME_Z, TRUSTED_Z - 1, TRUSTED_Z, TRUSTED_Z + 1, u32::MAX] {
        assert_eq!(may_mark(z), z >= TRUSTED_Z);
        assert!(!may_mark(z) || !may_submit(40, z, &shell), "a window at {z:#x}");
        assert!(may_submit(SHELL, z, &shell));
    }
    let handler = include_str!("../../../../compositor/src/server/handlers/scene_submit.rs");
    let sent = handler.find("may_submit(sender_pid, placed.z").unwrap();
    let mark = handler.find("if placed.curtain && !curtain_rule::may_mark(placed.z)").unwrap();
    let kept = handler.find("scene_submit::submit_layer(").unwrap();
    assert!(sent < mark && mark < kept);
    let mut d = desk(0xFFFF_FFFF, 0, false);
    d.scene.submit(layer(40, 4, 2, true)).unwrap();
    assert!(d.screen(Some(WALLPAPER)).iter().all(|&p| p == 0xFFFF_FFFF));
}

#[test]
fn a_submit_carries_the_mark_or_nothing_and_a_window_never_does() {
    let body = |words: &[u32]| words.iter().flat_map(|w| w.to_le_bytes()).collect::<Vec<u8>>();
    let read =
        |flags| crate::requests::place::scene_submit(&body(&[9, 0, 0, 0, W, H, TRUSTED_Z, flags]));
    assert!(!read(0).unwrap().curtain && read(1).unwrap().curtain);
    assert!(read(1).unwrap().layer(SHELL, W, H).unwrap().curtain);
    assert!([2, 3, 1 << 31, u32::MAX].iter().all(|&f| read(f).is_none()));
    let window = |flags| {
        let words = [9, 0, 0, 0, W, H, TRUSTED_Z, 1, 0, 0, flags, 0];
        crate::requests::place_keyed::scene_submit_layer(&body(&words))
    };
    assert!(!window(0).unwrap().placed.curtain && window(1).is_none());
}
