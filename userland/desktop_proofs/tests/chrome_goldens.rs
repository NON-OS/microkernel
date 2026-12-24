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

//! The menu bar's longest drop-down and the dock's tiles as a person sees them, at
//! the usual text size and the largest, on a 1080p canvas and a 4K one,
//! against their goldens in tests/goldens (the comparison of
//! setup_screen_proofs: one pixel in two thousand off by more than 8 in a
//! channel). Each drop-down is the shared `Menu` the shell builds from its
//! own rows (menubar_menu/rows.rs), drawn by the shell's menu view; the
//! dock, of the `desktop-dock` lane, by its dock view. SETUP_GOLDEN=update
//! writes them again. Its own binary: it sets the one display scale and
//! text size.

#[path = "../../boot_screen_proofs/tests/screens/deflate.rs"]
mod deflate;
#[path = "../../setup_screen_proofs/tests/screens/golden.rs"]
mod golden;
#[path = "../../setup_screen_proofs/tests/screens/png.rs"]
mod png;
#[path = "../../setup_screen_proofs/tests/screens/shot.rs"]
mod shot;

/// The menu bar's rows, under the `super::action` path they name.
#[path = "../../capsule_desktop_shell/src/render/menubar_menu"]
mod menubar_menu {
    pub mod action;
    mod rows;

    /// The rows of the first title, the longest the menu bar drops down:
    /// the focused app's (the desktop's are as long, one row named apart).
    pub fn app() -> &'static [action::Row] {
        rows::APP_ITEMS
    }

    /// Every title's rows, in the menu bar's order.
    pub fn every() -> [&'static [action::Row]; 6] {
        [
            rows::APP_ITEMS,
            rows::DESKTOP_ITEMS,
            rows::FILE_ITEMS,
            rows::VIEW_ITEMS,
            rows::GO_ITEMS,
            rows::HELP_ITEMS,
        ]
    }
}

use desktop_proofs::battery_text::{tip, Ac, BarIcon, Battery, TimeLeft, SPOKEN_MAX};
use desktop_proofs::shell_layer::layer;
use desktop_proofs::shell_menu_view::{bounds, draw};
use desktop_proofs::shell_tip_view::{draw as tip_draw, place, TIP_MAX_W};
use desktop_proofs::ui_font::{menubar_h, px, set_scale};
use nonos_toolkit::font::ttf::text_scale;
use nonos_toolkit::widgets::{Item, Menu, Pointer, Rect};
use shot::Shot;

use golden::check;

/// The canvases and their display scale in quarters, as the shell takes it
/// from the short side (state/scale.rs).
const CANVASES: [(u32, u32, u32); 2] = [(1920, 1080, 5), (3840, 2160, 8)];
/// The usual text size and the largest (text_scale.rs).
const SIZES: [(u8, &str); 2] = [(1, "usual"), (7, "largest")];
/// The desktop's colour behind a drop-down.
const DESK: u32 = 0xFF10_1620;

fn set(q: u32, steps: u8) {
    set_scale(q);
    nonos_toolkit::design::scale::set_scale(q);
    text_scale::set_steps(steps);
}

/// The drop-down of `rows` opened under a title at `x`, as it lands on a
/// `w` by `h` screen, with the corner of the screen it lies in.
fn dropdown(rows: &[menubar_menu::action::Row], x: u32, (w, h): (u32, u32)) -> Shot {
    let items: Vec<Item> = rows.iter().map(|&(label, _)| Item::new(label)).collect();
    let menu = Menu::new(&items);
    let at = menu.place(Rect { x, y: 0, w: px(60), h: menubar_h() }, bounds(w, h));
    // The corner of the screen right and below of the title, with a margin
    // for the shadow round the menu.
    let (cw, ch) = ((at.x + at.w + px(32)).min(w), (at.y + at.h + px(32)).min(h));
    let mut words = vec![DESK; (cw * ch) as usize];
    // SAFETY: `words` is this test's Vec of `cw` by `ch` words, held by
    // nothing else while the layer draws.
    let mut fb = unsafe { layer(words.as_mut_ptr() as u64, cw * 4, cw, ch) };
    draw(&mut fb, Menu::new(&items), at, &Pointer::new());
    Shot { w: cw, h: ch, px: words.into_iter().map(|p| 0xFF00_0000 | p).collect() }
}

/// The bar icons' longest tooltips, in the shell's own words: the battery
/// low and off the charger with the longest time a line says, and the
/// network not connected.
fn tips() -> [(&'static str, String); 2] {
    let mut buf = [0u8; SPOKEN_MAX];
    let low = (Battery::Percent(7), Ac::Offline, TimeLeft::ToEmpty(23 * 60 + 50));
    let n = tip(BarIcon::Battery, (true, false), low, &mut buf);
    let battery = String::from_utf8(buf[..n].to_vec()).unwrap();
    let none = (Battery::None, Ac::Unknown, TimeLeft::Idle);
    let n = tip(BarIcon::Net, (false, false), none, &mut buf);
    let net = String::from_utf8(buf[..n].to_vec()).unwrap();
    [("battery", battery), ("net", net)]
}

/// Where a bar icon sits near the bar's right end on a `w` wide screen.
fn icon(w: u32) -> Rect {
    Rect { x: w - px(150), y: 0, w: px(16), h: menubar_h() }
}

/// The tooltip of `words` opened below a bar icon on a `w` by `h` screen,
/// with the corner of the screen it lies in.
fn tip_shot(words: &str, (w, h): (u32, u32)) -> Shot {
    let at = place(words, icon(w), bounds(w, h));
    let (x0, ch) = (at.x.saturating_sub(px(32)), (at.y + at.h + px(32)).min(h));
    let mut words_px = vec![DESK; (w * ch) as usize];
    // SAFETY: `words_px` is this test's Vec of `w` by `ch` words, held by
    // nothing else while the tooltip draws into it, and it outlives the layer.
    let mut fb = unsafe { layer(words_px.as_mut_ptr() as u64, w * 4, w, ch) };
    tip_draw(&mut fb, words, icon(w), bounds(w, h));
    let cw = w - x0;
    let shot = (0..ch)
        .flat_map(|y| (x0..w).map(move |x| (y * w + x) as usize))
        .map(|i| 0xFF00_0000 | words_px[i])
        .collect();
    Shot { w: cw, h: ch, px: shot }
}

/// NØNOS does not sleep in this release (S3 and suspend-to-idle ship off,
/// capsule_acpi/src/suspend/switch.rs), so no title offers it: a row that
/// did would do nothing. The sleep key says so instead (state/system_key.rs).
#[test]
fn no_title_offers_sleep() {
    for rows in menubar_menu::every() {
        for (label, _) in rows {
            let l = label.to_ascii_lowercase();
            for word in ["sleep", "suspend", "hibernate", "standby"] {
                assert!(!l.contains(word), "{label:?} offers {word}");
            }
        }
    }
}

/// The app's drop-down is the one drawn against goldens because no title
/// drops down more rows; a longer one would need its own golden.
#[test]
fn no_title_drops_down_more_rows_than_the_apps() {
    let app = menubar_menu::app().len();
    for rows in menubar_menu::every() {
        assert!(rows.len() <= app, "{:?} has more rows than the app's", rows[0]);
    }
}

/* One golden test: the scale and the text size are one setting for the process. */
#[test]
fn the_menu_bars_drop_downs_match_their_goldens_at_every_size_and_canvas() {
    for (w, h, q) in CANVASES {
        for (steps, size) in SIZES {
            set(q, steps);
            // The dock lane adds a row to it (rows.rs).
            let lane = if cfg!(feature = "desktop-dock") { "_dock" } else { "" };
            check(
                &format!("menubar_app{lane}_{size}"),
                &dropdown(menubar_menu::app(), px(120), (w, h)),
            );
            // A bar tooltip is read whole: narrower than its cap, so no word
            // is cut with `…`, below the bar and on the screen.
            for (name, words) in tips() {
                let at = place(&words, icon(w), bounds(w, h));
                assert!(at.w < px(TIP_MAX_W), "{name} at {w}x{h}, {size}: cut");
                assert!(at.y >= menubar_h(), "{name}: over the bar");
                assert!(at.x + at.w <= w && at.y + at.h <= h, "{name}: off the screen");
                check(&format!("bar_tip_{name}_{size}"), &tip_shot(&words, (w, h)));
            }
            // The dock's tiles are icons alone: one golden a canvas.
            #[cfg(feature = "desktop-dock")]
            if steps == 1 {
                check("dock", &dock((w, h)));
            }
        }
    }
    set(4, 1);
}

/// The dock's tiles, as the shell lays them out on a `w` by `h` screen:
/// closed, open, focused and off, drawn on the dock's panel; the band of the
/// screen the dock and its shadow take (`dock_area_rect`).
#[cfg(feature = "desktop-dock")]
fn dock((w, h): (u32, u32)) -> Shot {
    use desktop_proofs::render::layout::*;
    use desktop_proofs::shell_dock_view::{draw, row, Tile};
    use nonos_toolkit::icons::IconId;
    let d = bottom_dock_rect(w, h);
    let t = Tile { icon: IconId::Terminal, open: false, active: false, pulsing: false, off: false };
    let tiles = [t, Tile { open: true, ..t }, Tile { active: true, ..t }, Tile { off: true, ..t }];
    let (top, th) = (d.y + dock_box_inset(), d.h - 2 * dock_box_inset());
    let boxes = row(d.x + dock_pad(), top, taskbar_entry_w(), th, dock_stride(), tiles.len());
    let mut words = vec![DESK; (w * h) as usize];
    // SAFETY: `words` is this test's Vec of `w` by `h` words, held by
    // nothing else while the dock draws into it, and it outlives the layer.
    let mut fb = unsafe { layer(words.as_mut_ptr() as u64, w * 4, w, h) };
    draw(&mut fb, &tiles, &boxes, px(21), &Pointer::new());
    let band = dock_area_rect(w, h);
    let px: Vec<u32> = words[(band.y * w) as usize..].iter().map(|p| 0xFF00_0000 | p).collect();
    Shot { w, h: h - band.y, px }
}
