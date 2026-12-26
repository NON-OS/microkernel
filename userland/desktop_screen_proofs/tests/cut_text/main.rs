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

//! No word of the desktop is cut, at the largest Text size and in high
//! contrast, on the 1024x768 canvas of a screen with no GPU, on 1080p and
//! on 3840x2160:
//! every frame the shell draws in every state a person brings up (the bare
//! desk with its icons, each menu-bar drop-down, the desk's menu for the desk
//! and for an icon, power off, both bar tooltips, the window switcher with
//! fifty windows, a full panel of toasts) is painted with the toolkit
//! watching its text (toolkit text/watch.rs), and fails on any line laid
//! short with an ellipsis and on any run drawn past its clip or the screen's
//! edge, naming it. Then the high-contrast frames at the largest size are
//! held to goldens on both canvases. In the dock's lane (Cargo.toml) every
//! frame has the dock drawn too, its goldens named `_dock`, and the dock is
//! held to fit each canvas with every tile on it. Its own binary: the scale,
//! the Text size and the theme are the process's. SETUP_GOLDEN=update
//! refreshes the frames.

#[path = "../../../boot_screen_proofs/tests/screens/deflate.rs"]
mod deflate;
#[path = "../../../setup_screen_proofs/tests/screens/golden.rs"]
mod golden;
#[path = "../../../setup_screen_proofs/tests/screens/png.rs"]
mod png;
#[path = "../../../setup_screen_proofs/tests/screens/shot.rs"]
mod shot;

use desktop_screen_proofs::desk::toolkit::font::ttf;
use desktop_screen_proofs::desk::toolkit::text::{self, watch};
use desktop_screen_proofs::desk::toolkit::theme::{store, theme_of};
use desktop_screen_proofs::desk::toolkit::widgets::text::clip_by;
use desktop_screen_proofs::desk::{paint_seen, set_battery_state, text_scale};
use desktop_screen_proofs::render::ui_font::set_scale;
use desktop_screen_proofs::state::indicators::battery_text::BarIcon;
use desktop_screen_proofs::state::toast::UptimeMs;
use desktop_screen_proofs::state::LAUNCHER_APPS;
use desktop_screen_proofs::state::{track_window_opened, Context, NotifyLevel};
use desktop_screen_proofs::vfs_client::Entry;

use golden::check;
use shot::Shot;

const CANVASES: [(u32, u32); 3] = [(1024, 768), (1920, 1080), (3840, 2160)];
/// The canvases the high-contrast goldens were taken on.
const HIGH_CONTRAST_GOLDENS: [(u32, u32); 2] = [(1024, 768), (1920, 1080)];
/// The smallest canvas and the largest, for the goldens at the largest size.
const LARGEST_GOLDENS: [(u32, u32); 2] = [(1024, 768), (3840, 2160)];
/// The usual Text size and the largest.
const STEPS: [u8; 2] = [1, 7];
/// One test at a time: the scale, the Text size and the theme are the
/// process's.
static ONE: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn one() -> std::sync::MutexGuard<'static, ()> {
    ONE.lock().unwrap_or_else(|e| e.into_inner())
}

/// The uptime of the `demo_screen_proofs` libc shim.
const NOW: i64 = 8_049_000;

fn icons(c: &mut Context) {
    c.desktop_items = ["Notes", "Pictures", "Screenshots", "budget-2026.ods", "Holiday photos"]
        .iter()
        .map(|n| Entry { name: (*n).into(), is_dir: !n.contains('.'), children: 12 })
        .collect();
}

fn bare(_: &mut Context) {}

fn menu(i: usize) -> impl Fn(&mut Context) {
    move |c: &mut Context| c.menubar.open = Some(i)
}

fn desk_menu(c: &mut Context) {
    c.desk_ui.desktop_menu = Some((c.width - 40, c.height - 120));
}

fn icon_menu(c: &mut Context) {
    c.desk_ui.desktop_menu = Some((c.width / 3, c.height / 3));
    c.desk_ui.menu_target = Some(3);
}

fn power_off(c: &mut Context) {
    c.trusted.power_off.ask();
}

fn battery_tip(c: &mut Context) {
    c.bar_tip = Some(BarIcon::Battery);
}

fn net_tip(c: &mut Context) {
    c.bar_tip = Some(BarIcon::Net);
}

fn fifty(c: &mut Context) {
    for i in 0..50u32 {
        let (pid, window_id) = (100 + i, 1);
        let app = i as usize % LAUNCHER_APPS.len().min(c.taskbar.open.len());
        track_window_opened(&mut c.taskbar, window_id, pid, app);
        c.switch.focused((pid, window_id));
    }
    for _ in 0..4 {
        c.switch.step(i64::MAX / 4, false);
    }
}

fn toasts(c: &mut Context) {
    let said: [(&[u8], NotifyLevel); 3] = [
        (b"Terminal opened", NotifyLevel::Info),
        (b"Files: the disk is almost full, 300 MB left", NotifyLevel::Warn),
        (b"Files: the copy stopped, the disk is out of room", NotifyLevel::Error),
    ];
    for (i, (text, level)) in said.iter().enumerate() {
        c.toasts.push(text, *level, UptimeMs(NOW - 2000 + 1000 * i as i64));
    }
}

/// What a scene does to the desktop before it is painted.
type Scene = Box<dyn Fn(&mut Context)>;

fn states() -> Vec<(String, Scene)> {
    let mut all: Vec<(String, Scene)> = vec![
        ("the bare desk".into(), Box::new(bare)),
        ("the desk menu".into(), Box::new(desk_menu)),
        ("an icon's menu".into(), Box::new(icon_menu)),
        ("power off".into(), Box::new(power_off)),
        ("the battery tooltip".into(), Box::new(battery_tip)),
        ("the network tooltip".into(), Box::new(net_tip)),
        ("the switcher with fifty windows".into(), Box::new(fifty)),
        ("three toasts".into(), Box::new(toasts)),
    ];
    for i in 0..5 {
        all.push((format!("drop-down {i}"), Box::new(menu(i))));
    }
    all
}

fn over(top: u32, under: u32) -> u32 {
    let a = top >> 24;
    let mix = |s: u32| (((top >> s) & 0xFF) * a + ((under >> s) & 0xFF) * (255 - a)) / 255;
    0xFF00_0000 | mix(16) << 16 | mix(8) << 8 | mix(0)
}

/// The frame in `state`, and the text the toolkit saw cut while drawing it.
fn paint(w: u32, h: u32, state: &dyn Fn(&mut Context)) -> (Shot, Vec<String>) {
    let _ = watch::take();
    let set = |c: &mut Context| {
        set_scale(c.scale);
        icons(c);
        state(c);
    };
    let (d, ()) = paint_seen(w, h, set, |_| ());
    let cut = watch::take().into_iter().map(|(k, t)| format!("{k:?} {t:?}")).collect();
    let px = d.chrome.iter().zip(&d.desk).map(|(&t, &u)| over(t, over(u, 0))).collect();
    (Shot { w, h, px }, cut)
}

/// The watch itself: a line laid short, a run past the right edge, one past
/// the foot and one inside, each seen as it is.
fn watch_sees_a_cut() {
    let _ = watch::take();
    let long = "a line far too long for the room it is given";
    let short = text::fit_end(long, 40, |s| s.len() as u32 * 8);
    assert_ne!(short, long);
    let clipped = clip_by("Screenshots", 40, |s| s.len() as i32 * 8);
    assert_eq!(clipped, "Scree");
    let mut px = vec![0u32; 200 * 40];
    let pen = ttf::draw_text(&mut px, 200, 200, 40, 170, 4, "Settings", 0xFFFF_FFFF, 16.0, false);
    assert!(pen > 200, "the run ends past the edge, at {pen}");
    ttf::draw_text(&mut px, 200, 200, 40, 4, 30, "Files", 0xFFFF_FFFF, 16.0, false);
    ttf::draw_text(&mut px, 200, 200, 40, 4, 4, "Clock", 0xFFFF_FFFF, 16.0, false);
    let seen: Vec<(watch::Kind, String)> = watch::take();
    let want = [
        (watch::Kind::Ellipsis, long.to_string()),
        (watch::Kind::Cut, "Screenshots".to_string()),
        (watch::Kind::Clipped, "Settings".to_string()),
        (watch::Kind::Clipped, "Files".to_string()),
    ];
    assert_eq!(seen, want, "the watch sees each cut and nothing whole");
}

/* One test: the scale, the Text size and the theme are one setting each. */
#[test]
fn no_word_of_the_desktop_is_cut_at_the_largest_size_or_in_high_contrast() {
    let _one = one();
    const { assert!(watch::WATCHING, "the toolkit is built watching its text") };
    watch_sees_a_cut();
    set_battery_state(57 | 1 << 8 | 1 << 9 | 1 << 11 | 1 << 12);
    let mut cuts = Vec::new();
    let mut frames = 0;
    for high in [false, true] {
        store::replace(theme_of(0, high));
        for (w, h) in CANVASES {
            for steps in STEPS {
                text_scale::set_steps(steps);
                for (name, state) in states() {
                    let (_, cut) = paint(w, h, &*state);
                    frames += 1;
                    let at = format!("{w}x{h} Text step {steps} high contrast {high}, {name}");
                    cuts.extend(cut.into_iter().map(|c| format!("{at}: {c}")));
                }
            }
        }
    }
    store::replace(theme_of(0, false));
    text_scale::set_steps(1);
    set_battery_state(-19);
    assert!(frames >= 100, "only {frames} frames");
    assert!(cuts.is_empty(), "{} runs cut:\n{}", cuts.len(), cuts.join("\n"));
}

#[test]
fn the_high_contrast_desktop_at_the_largest_size_matches_its_goldens() {
    let _one = one();
    let named: [(&str, Scene); 3] = [
        ("desktop_29_high_contrast_largest", Box::new(bare)),
        ("desktop_30_high_contrast_menu_largest", Box::new(menu(0))),
        ("desktop_31_high_contrast_toasts_largest", Box::new(toasts)),
    ];
    store::replace(theme_of(0, true));
    text_scale::set_steps(7);
    set_battery_state(57 | 1 << 8 | 1 << 9 | 1 << 11 | 1 << 12);
    for (w, h) in HIGH_CONTRAST_GOLDENS {
        for (name, state) in &named {
            let (shot, cut) = paint(w, h, &**state);
            assert!(cut.is_empty(), "{name} {w}x{h}: {cut:?}");
            match cfg!(feature = "desktop-dock") {
                true => check(&format!("{name}_dock"), &shot),
                false => check(name, &shot),
            }
        }
    }
    store::replace(theme_of(0, false));
    text_scale::set_steps(1);
    set_battery_state(-19);
}

/* The top bar and a menu (with the dock where the shell builds one) at the
 * largest Text size, on the smallest canvas and the largest: no word cut,
 * and the frame as kept. */
#[test]
fn the_bar_menus_and_dock_at_the_largest_size_match_their_goldens() {
    let _one = one();
    let named: [(&str, Scene); 2] = [
        ("desktop_39_bar_largest", Box::new(bare)),
        ("desktop_40_menu_largest", Box::new(menu(0))),
    ];
    text_scale::set_steps(7);
    set_battery_state(57 | 1 << 8 | 1 << 9 | 1 << 11 | 1 << 12);
    for (w, h) in LARGEST_GOLDENS {
        for (name, state) in &named {
            let (shot, cut) = paint(w, h, &**state);
            assert!(cut.is_empty(), "{name} {w}x{h}: {cut:?}");
            match cfg!(feature = "desktop-dock") {
                true => check(&format!("{name}_dock"), &shot),
                false => check(name, &shot),
            }
        }
    }
    text_scale::set_steps(1);
    set_battery_state(-19);
}

#[cfg(feature = "desktop-dock")]
#[test]
fn the_dock_fits_each_canvas_with_every_tile_on_it() {
    use desktop_screen_proofs::render::dock_tile_hit;
    use desktop_screen_proofs::render::layout::{
        bottom_dock_rect, dock_pad, launchpad_slot_x, taskbar_entry_w,
    };
    use desktop_screen_proofs::state::apps::DOCK_APPS;
    let _one = one();
    for (w, h) in CANVASES {
        // The scale the shell takes for the canvas, as it stays after.
        paint_seen(w, h, |c| set_scale(c.scale), |_| ());
        let d = bottom_dock_rect(w, h);
        // Its last slot, the Launchpad's, and the padding after it, inside it.
        let end = launchpad_slot_x(d) + taskbar_entry_w() + dock_pad();
        assert!(end <= d.x + d.w, "{w}x{h}: the Launchpad slot ends at {end}, past {d:?}");
        assert!(d.x + d.w <= w && d.y + d.h <= h, "{w}x{h}: the dock {d:?} runs off");
        let y = d.y + d.h / 2;
        let mut seen: Vec<usize> =
            (d.x..d.x + d.w).filter_map(|x| dock_tile_hit(w, h, x, y)).collect();
        seen.dedup();
        assert_eq!(
            seen,
            (0..DOCK_APPS).collect::<Vec<_>>(),
            "{w}x{h}: every tile, in order, on the dock"
        );
    }
}
