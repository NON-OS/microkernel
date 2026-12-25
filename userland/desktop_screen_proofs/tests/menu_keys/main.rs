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

//! The menu bar by keys alone, at every Text size, on the 1024x768 canvas of
//! a screen with no GPU and on 1080p. With no dock, Super+Space opens the
//! first title with its first row ringed; Left and Right reach every title
//! the bar shows, and Down every live row of each, in order and round the
//! end; Enter does the ringed row and closes the menu, Esc closes it, and the
//! pointer moving takes the rows back. Every frame of the walk is watched
//! for a cut word, and the ring is drawn on the ringed row and nowhere else.

#![cfg(not(feature = "desktop-dock"))]

#[path = "../../../boot_screen_proofs/tests/screens/deflate.rs"]
mod deflate;
#[path = "../../../setup_screen_proofs/tests/screens/golden.rs"]
mod golden;
#[path = "../../../setup_screen_proofs/tests/screens/png.rs"]
mod png;
#[path = "../../../setup_screen_proofs/tests/screens/shot.rs"]
mod shot;

use desktop_screen_proofs::desk::toolkit::text::watch;
use desktop_screen_proofs::desk::{paint_seen, text_scale};
use desktop_screen_proofs::render::menubar_menu;
use desktop_screen_proofs::render::ui_font::set_scale;
use desktop_screen_proofs::server::handlers::{dialog_key, menubar_click, menubar_key};
use desktop_screen_proofs::state::input_source_rule::Router;
use desktop_screen_proofs::state::Context;

use golden::check;
use shot::Shot;

/// The key codes app_skeleton names (input/keys.rs).
const KEY_ENTER: u32 = 0x0D;
const KEY_ESC: u32 = 0x1B;
const KEY_UP: u32 = 0x1201;
const KEY_DOWN: u32 = 0x1202;
const KEY_LEFT: u32 = 0x1203;
const KEY_RIGHT: u32 = 0x1204;
const KEY_HOME: u32 = 0x1205;
const KEY_END: u32 = 0x1206;

const CANVASES: [(u32, u32); 2] = [(1024, 768), (1920, 1080)];
/// Every step of the Text size, the usual one (1) to the largest (7).
const STEPS: std::ops::RangeInclusive<u8> = 0..=7;
/// The titles of the menu bar (render/menubar_menu/items.rs).
const TITLES: usize = 5;
static ONE: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn one() -> std::sync::MutexGuard<'static, ()> {
    ONE.lock().unwrap_or_else(|e| e.into_inner())
}

/// What a walk ends on: the open title, the ringed row, its action's name.
type Seen = (Option<usize>, Option<usize>, Option<String>);

fn seen(c: &Context) -> Seen {
    let (open, row) = (c.menubar.open, c.menubar.key_row);
    let act =
        open.zip(row).and_then(|(t, r)| menubar_menu::action(c, t, r)).map(|a| format!("{a:?}"));
    (open, row, act)
}

/* Super+Space, then `keys`, on a fresh desktop; the frame drawn after them,
 * what the watch saw cut in it, and what the menu bar is on. */
fn walk(w: u32, h: u32, keys: &[u32]) -> (Shot, Vec<String>, Seen) {
    let _ = watch::take();
    let set = |c: &mut Context| {
        set_scale(c.scale);
        menubar_key::toggle(c);
        keys.iter().for_each(|&k| press(c, k));
    };
    let (d, s) = paint_seen(w, h, set, seen);
    let cut = watch::take().into_iter().map(|(k, t)| format!("{k:?} {t:?}")).collect();
    let px = d.chrome.iter().zip(&d.desk).map(|(&t, &u)| over(t, over(u, 0))).collect();
    (Shot { w, h, px }, cut, s)
}

/* A key from the router, offered to what is up as the shell offers it
 * (server/input/key.rs): a menu that is open takes it. */
fn press(c: &mut Context, k: u32) {
    let routed = Router::Pinned(7).frame(7).expect("the router's frame");
    assert!(dialog_key::key(c, routed, k), "an open menu holds the key");
}

fn over(top: u32, under: u32) -> u32 {
    let a = top >> 24;
    let mix = |s: u32| (((top >> s) & 0xFF) * a + ((under >> s) & 0xFF) * (255 - a)) / 255;
    0xFF00_0000 | mix(16) << 16 | mix(8) << 8 | mix(0)
}

/* The keys that walk to title `t`, row `n` steps down. */
fn to(t: usize, n: usize) -> Vec<u32> {
    let mut k = vec![KEY_RIGHT; t];
    k.extend(std::iter::repeat_n(KEY_DOWN, n));
    k
}

#[test]
fn every_title_and_every_row_is_reached_by_keys_with_no_word_cut_at_every_text_size() {
    let _one = one();
    let mut cuts = Vec::new();
    for (w, h) in CANVASES {
        for steps in STEPS {
            text_scale::set_steps(steps);
            let at = |s: &str| format!("{w}x{h} Text step {steps}: {s}");
            let (_, cut, first) = walk(w, h, &[]);
            assert_eq!(
                (first.0, first.1),
                (Some(0), Some(0)),
                "{}",
                at("Super+Space opens the first row")
            );
            cuts.extend(cut.into_iter().map(|c| at(&c)));
            for t in 0..TITLES {
                // Every row the title has, from its table.
                let rows: Vec<String> = (0..)
                    .map_while(|r| {
                        paint_seen(w, h, |c| set_scale(c.scale), |c| menubar_menu::action(c, t, r))
                            .1
                    })
                    .map(|a| format!("{a:?}"))
                    .collect();
                let mut reached = Vec::new();
                for n in 0..=rows.len() {
                    let (_, cut, s) = walk(w, h, &to(t, n));
                    assert_eq!(s.0, Some(t), "{}", at(&format!("Right {t} times opens title {t}")));
                    cuts.extend(cut.into_iter().map(|c| at(&format!("title {t} row {n}: {c}"))));
                    reached.push(s.2.expect("a row is ringed"));
                }
                let (back, round) = (reached.pop(), reached[0].clone());
                assert_eq!(
                    back,
                    Some(round),
                    "{}",
                    at(&format!("Down past the last row of {t} comes round"))
                );
                assert_eq!(
                    reached,
                    rows,
                    "{}",
                    at(&format!("Down reaches every row of title {t}"))
                );
                let (_, _, up) = walk(w, h, &[&to(t, 0)[..], &[KEY_UP]].concat());
                assert_eq!(
                    up.2.as_ref(),
                    rows.last(),
                    "{}",
                    at("Up from the first row is the last")
                );
                let (_, _, end) = walk(w, h, &[&to(t, 0)[..], &[KEY_END]].concat());
                let (_, _, home) = walk(w, h, &[&to(t, 0)[..], &[KEY_END, KEY_HOME]].concat());
                assert_eq!(
                    (end.2.as_ref(), home.2.as_ref()),
                    (rows.last(), rows.first()),
                    "{}",
                    at("End, Home")
                );
            }
            let (_, _, round) = walk(w, h, &[KEY_RIGHT; TITLES]);
            assert_eq!(round.0, Some(0), "{}", at("Right past the last title comes round"));
            let (_, _, left) = walk(w, h, &[KEY_LEFT]);
            assert_eq!(left.0, Some(TITLES - 1), "{}", at("Left from the first title is the last"));
        }
    }
    text_scale::set_steps(1);
    assert!(cuts.is_empty(), "{} runs cut:\n{}", cuts.len(), cuts.join("\n"));
}

#[test]
fn enter_does_the_ringed_row_and_esc_and_the_pointer_give_the_menu_back() {
    let _one = one();
    let (w, h) = CANVASES[0];
    text_scale::set_steps(7);
    // Title 0 row 0 is Refresh Desktop with no window focused: Enter does it
    // and closes the drop-down.
    let (_, _, done) = walk(w, h, &[KEY_ENTER]);
    assert_eq!(done, (None, None, None), "Enter closes the menu once it has done the row");
    let (_, _, esc) = walk(w, h, &[KEY_DOWN, KEY_ESC]);
    assert_eq!(esc, (None, None, None), "Esc closes it");
    let moved = |c: &mut Context| {
        set_scale(c.scale);
        menubar_key::toggle(c);
        press(c, KEY_DOWN);
        let r = menubar_menu::frame(c).expect("the drop-down");
        menubar_click::motion(c, r.x + r.w / 2, r.y + r.h / 2);
    };
    let (_, after) = paint_seen(w, h, moved, seen);
    assert_eq!(
        (after.0, after.1),
        (Some(0), None),
        "the pointer moving takes the rows from the keys"
    );
    let twice = |c: &mut Context| {
        set_scale(c.scale);
        menubar_key::toggle(c);
        menubar_key::toggle(c);
    };
    let (_, closed) = paint_seen(w, h, twice, seen);
    assert_eq!(closed, (None, None, None), "Super+Space again closes the menu bar");
    text_scale::set_steps(1);
}

#[test]
fn the_ring_is_drawn_on_the_ringed_row_alone() {
    let _one = one();
    for (w, h) in CANVASES {
        for steps in [1, 7] {
            text_scale::set_steps(steps);
            let (keyed, _, _) = walk(w, h, &[KEY_DOWN]);
            // The same row lit by the pointer, with no ring.
            let pointed = |c: &mut Context| {
                set_scale(c.scale);
                menubar_key::toggle(c);
                press(c, KEY_DOWN);
                c.menubar.key_row = None;
            };
            let (d, frame) =
                paint_seen(w, h, pointed, |c| menubar_menu::frame(c).expect("the drop-down"));
            let plain: Vec<u32> =
                d.chrome.iter().zip(&d.desk).map(|(&t, &u)| over(t, over(u, 0))).collect();
            let off: Vec<(u32, u32)> = (0..w * h)
                .filter(|&i| keyed.px[i as usize] != plain[i as usize])
                .map(|i| (i % w, i / w))
                .collect();
            assert!(!off.is_empty(), "{w}x{h} step {steps}: no ring drawn");
            let inside = |&(x, y): &(u32, u32)| {
                x >= frame.x && x < frame.x + frame.w && y >= frame.y && y < frame.y + frame.h
            };
            assert!(
                off.iter().all(inside),
                "{w}x{h} step {steps}: the ring strays outside the drop-down"
            );
        }
    }
    text_scale::set_steps(1);
}

#[test]
fn each_title_opened_by_keys_at_the_largest_size_matches_its_golden() {
    let _one = one();
    text_scale::set_steps(7);
    for (w, h) in CANVASES {
        for t in 0..TITLES {
            let (shot, cut, _) = walk(w, h, &to(t, 1));
            assert!(cut.is_empty(), "title {t} {w}x{h}: {cut:?}");
            check(&format!("desktop_38_keys_title_{t}_largest"), &shot);
        }
    }
    text_scale::set_steps(1);
}
