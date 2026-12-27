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

//! A band frame is the frame drawn whole: the shell kept as two backings a
//! surface, as it is booted, walks through the frames that change part of
//! the screen, each drawn by the shell's own repaint as the band of rows it
//! changed (render/band_frame.rs). After every step, on the desk and on the
//! chrome, the frame the compositor reads is held pixel for pixel to the
//! same state drawn whole on a backing of its own. The compositor is played
//! by taking each new frame, as a present it accepts, and on every third
//! step by refusing it, so a frame that waits on the hidden backing is held
//! too. The steps: a menu-bar drop-down opened, its rows lit one by one
//! (the cursor moving over them), another title's drop-down, closed; the
//! right-click menu over the desk and its rows; the bar icon's tooltip shown
//! and taken away; toasts put up over open menus and taken down; Alt+Tab
//! pressed through ten windows and back, and six of them closed under it,
//! the strip shown in its band; and the
//! same walk at 1024x768 and 1920x1080. The first whole frame on the two
//! backings keeps no frame on the heap, and a part frame is then drawn as
//! its band with none to draw it on. Its own binary: the text size, the
//! scale and the off-screen frame are the process's.

// The frames here are of the desktop with no dock (Cargo.toml).
#![cfg(not(feature = "desktop-dock"))]

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

use desktop_screen_proofs::desk::paint_seen;
use desktop_screen_proofs::render::band_frame::Apart;
use desktop_screen_proofs::render::chrome::frame::band;
use desktop_screen_proofs::render::layout::Rect;
use desktop_screen_proofs::render::switch::strip_area;
use desktop_screen_proofs::render::ui_font::set_scale;
use desktop_screen_proofs::render::{
    desktop_icons, desktop_menu, menubar_menu, paint_chrome, toasts, topbar, Changed,
};
use desktop_screen_proofs::server::handlers::menubar_click;
#[cfg(not(feature = "desktop-dock"))]
use desktop_screen_proofs::server::handlers::menubar_key;
use desktop_screen_proofs::server::repaint::{
    repaint, repaint_dropdown, repaint_part, repaint_strip, repaint_tip,
};
use desktop_screen_proofs::state::ctx::flip::Flip;
use desktop_screen_proofs::state::toast::UptimeMs;
use desktop_screen_proofs::state::{track_window_opened, Context, NotifyLevel};
use desktop_screen_proofs::vfs_client::Entry;
use desktop_screen_proofs::SCENE_APPS;
use nonos_libc::scene::{set, Scene};

/// The arrow keys' codes, as app_skeleton names them (input/keys.rs).
#[cfg(not(feature = "desktop-dock"))]
const KEY_UP: u32 = 0x1201;
#[cfg(not(feature = "desktop-dock"))]
const KEY_DOWN: u32 = 0x1202;
#[cfg(not(feature = "desktop-dock"))]
const KEY_RIGHT: u32 = 0x1204;

/// The uptime of the `demo_screen_proofs` libc shim.
const NOW: i64 = 8_049_000;

/// The four backings of the shell's two surfaces, and one of each to draw
/// the same state whole on.
struct Backings {
    desk: [Vec<u32>; 2],
    chrome: [Vec<u32>; 2],
    whole_desk: Vec<u32>,
    whole_chrome: Vec<u32>,
}

impl Backings {
    fn new(words: usize) -> Self {
        let b = || vec![0u32; words];
        Backings { desk: [b(), b()], chrome: [b(), b()], whole_desk: b(), whole_chrome: b() }
    }
}

fn va(b: &mut [u32]) -> u64 {
    b.as_mut_ptr() as u64
}

fn read(va: u64, words: usize) -> Vec<u32> {
    // SAFETY: every va read here is one of the test's own backings of
    // `words` pixels, which nothing writes while it is copied out.
    unsafe { core::slice::from_raw_parts(va as *const u32, words) }.to_vec()
}

/// Whether the compositor takes the frames of this step.
static TAKE: AtomicBool = AtomicBool::new(true);
/// The surface handles a present or submit of this step named.
static ASKED: Mutex<Vec<u64>> = Mutex::new(Vec::new());

/// The compositor (pid 7 of the fixed machine, port 4007): every call
/// answered with status 0 but a present or submit on a step it refuses.
fn compositor(name: &str, ask: &[u8]) -> Option<Vec<u8>> {
    if name != "compositor" || ask.len() < 28 {
        return None;
    }
    let op = u16::from_le_bytes([ask[6], ask[7]]);
    let shows = op == 0x0022 || op == 0x0002;
    if shows {
        let handle = u64::from_le_bytes(ask[20..28].try_into().ok()?);
        ASKED.lock().ok()?.push(handle);
    }
    let status: i32 = if shows && !TAKE.load(Ordering::SeqCst) { -1 } else { 0 };
    let mut reply = ask[..20].to_vec();
    reply[16..20].copy_from_slice(&4u32.to_le_bytes());
    reply.extend_from_slice(&status.to_le_bytes());
    Some(reply)
}

/// What the compositor is shown of one surface: a frame it took is on the
/// shown backing; a frame it refused waits on the hidden one until the next
/// it takes.
#[derive(Default)]
struct Screen {
    shown: usize,
    waiting: bool,
}

impl Screen {
    /// The frame to hold, on `f`, `words` pixels, after a step.
    fn frame(&mut self, f: Flip, words: usize) -> Vec<u32> {
        let asked = ASKED
            .lock()
            .map(|a| a.contains(&f.next_handle()) || a.contains(&f.shown_handle()))
            .unwrap_or(false);
        if f.shown != self.shown {
            (self.shown, self.waiting) = (f.shown, false);
        } else if asked && !TAKE.load(Ordering::SeqCst) {
            self.waiting = true;
        }
        match self.waiting {
            true => read(f.next_va(), words),
            false => read(f.shown_va(), words),
        }
    }
}

/// The step's frames against the same state drawn whole; a step is named
/// for the failure it would leave.
struct Walk<'a> {
    b: &'a mut Backings,
    screens: [Screen; 2],
    words: usize,
    steps: usize,
    at: String,
}

impl Walk<'_> {
    fn check(&mut self, ctx: &mut Context, step: &str) {
        let words = self.words;
        let desk = self.screens[0].frame(ctx.desk, words);
        let chrome = self.screens[1].frame(ctx.chrome, words);
        // The same state drawn whole, on backings of its own, the shell's
        // own two put back after.
        let (keep_desk, keep_chrome, keep_apart) = (ctx.desk, ctx.chrome, ctx.apart);
        ctx.desk = Flip::single(va(&mut self.b.whole_desk));
        ctx.chrome = Flip::single(va(&mut self.b.whole_chrome));
        paint_chrome(ctx);
        let (want_desk, want_chrome) = (self.b.whole_desk.clone(), self.b.whole_chrome.clone());
        (ctx.desk, ctx.chrome, ctx.apart) = (keep_desk, keep_chrome, keep_apart);
        if let Ok(mut a) = ASKED.lock() {
            a.clear();
        }
        let at = format!("{} after {step}", self.at);
        let ww = ctx.stride as usize / 4;
        let off = |a: &[u32], b: &[u32]| {
            let d: Vec<usize> =
                a.iter().zip(b).enumerate().filter(|(_, (x, y))| x != y).map(|(i, _)| i).collect();
            let (mut x0, mut y0, mut x1, mut y1) = (usize::MAX, usize::MAX, 0, 0);
            for i in &d {
                let (x, y) = (i % ww, i / ww);
                x0 = x0.min(x);
                y0 = y0.min(y);
                x1 = x1.max(x);
                y1 = y1.max(y);
            }
            format!("{} in x {x0}..={x1} y {y0}..={y1}", d.len())
        };
        assert!(
            desk == want_desk,
            "{at}: the desk is {} pixels off the frame drawn whole",
            off(&desk, &want_desk)
        );
        assert!(
            chrome == want_chrome,
            "{at}: the chrome is {} pixels off the frame drawn whole",
            off(&chrome, &want_chrome)
        );
        self.steps += 1;
        // The compositor takes the next step's frames, but on every third.
        TAKE.store(!self.steps.is_multiple_of(3), Ordering::SeqCst);
        if let Ok(mut a) = ASKED.lock() {
            a.clear();
        }
    }
}

/// The box round `a` and `b`, as the motion handler takes it.
fn around(a: Rect, b: Rect) -> Rect {
    let (x, y) = (a.x.min(b.x), a.y.min(b.y));
    let (r, bottom) = ((a.x + a.w).max(b.x + b.w), (a.y + a.h).max(b.y + b.h));
    Rect { x, y, w: r - x, h: bottom - y }
}

fn rows(r: Rect) -> impl Iterator<Item = (i32, i32)> {
    let x = (r.x + r.w / 2) as i32;
    (0..r.h).step_by(7).map(move |dy| (x, (r.y + dy) as i32))
}

fn toasts_up(ctx: &mut Context, n: usize) {
    let said: [(&[u8], NotifyLevel); 3] = [
        (b"Terminal opened", NotifyLevel::Info),
        (b"Files: the disk is almost full", NotifyLevel::Warn),
        (b"Files: the copy stopped", NotifyLevel::Error),
    ];
    for (text, level) in said.iter().take(n) {
        ctx.toasts.push(text, *level, UptimeMs(NOW));
    }
    toasts::sync_toast_layer(ctx);
}

/// The walk, on the shell's own context at `w` by `h`.
fn walk(ctx: &mut Context, b: &mut Backings, w: u32, h: u32) -> usize {
    set_scale(ctx.scale);
    let words = (ctx.stride / 4 * ctx.height) as usize;
    let [d0, d1] = &mut b.desk;
    let [c0, c1] = &mut b.chrome;
    ctx.desk = Flip { va: [va(d0), va(d1)], handle: [11, 12], shown: 0 };
    ctx.chrome = Flip { va: [va(c0), va(c1)], handle: [21, 22], shown: 0 };
    ctx.apart = Apart::new();
    ctx.ports.compositor_port = 4007;
    set(Scene { answer: compositor, ..Scene::default() });
    let screens = [Screen::default(), Screen::default()];
    let mut walk = Walk { b, screens, words, steps: 0, at: format!("{w}x{h}") };
    // A whole frame first, as the shell paints when it starts. On two
    // backings it keeps no frame on the heap, and a part frame is drawn as
    // its band with none to draw it on. (The whole frames each step is
    // held to are drawn on one backing, and keep one.)
    repaint(ctx);
    assert_eq!(ctx.back.capacity(), 0, "{w}x{h}: two backings keep no frame on the heap");
    let part = Changed::Part(0, 0, ctx.width, 8);
    assert_eq!(band(ctx, part, &[], words), Some((0, 8)), "{w}x{h}: a part frame is a band");
    walk.check(ctx, "the first whole frame");
    for title in [0usize, 2, 1] {
        let was = menubar_menu::reach(ctx);
        ctx.menubar.open = Some(title);
        repaint_dropdown(ctx, was);
        walk.check(ctx, &format!("drop-down {title} opened"));
        let Some(panel) = menubar_menu::frame(ctx) else { continue };
        for (x, y) in rows(panel) {
            // As the shell's motion handler does (server/input/motion.rs).
            let (open, was) = (ctx.menubar.open, menubar_menu::reach(ctx));
            if menubar_click::motion(ctx, x as u32, y as u32) {
                match menubar_menu::frame(ctx).filter(|_| ctx.menubar.open == open) {
                    Some(panel) => repaint_part(ctx, panel),
                    None => repaint_dropdown(ctx, was),
                }
            }
            walk.check(ctx, &format!("drop-down {title} lit at {x},{y}"));
        }
    }
    // The menu bar by keys: each title in turn, and each row of it ringed.
    #[cfg(not(feature = "desktop-dock"))]
    {
        let was = menubar_menu::reach(ctx);
        ctx.menubar.open = None;
        repaint_dropdown(ctx, was);
        walk.check(ctx, "the drop-down closed before the keys");
        menubar_key::toggle(ctx);
        walk.check(ctx, "Super+Space opened the first title by keys");
        for t in 0..5 {
            for n in 0..6 {
                menubar_key::key(ctx, KEY_DOWN);
                walk.check(ctx, &format!("title {t} row step {n} by keys"));
            }
            menubar_key::key(ctx, KEY_RIGHT);
            walk.check(ctx, &format!("the title after {t} by keys"));
        }
        menubar_key::key(ctx, KEY_UP);
        walk.check(ctx, "Up by keys");
    }
    toasts_up(ctx, 2);
    walk.check(ctx, "two toasts put up over the open drop-down");
    let was = menubar_menu::reach(ctx);
    ctx.menubar.open = None;
    repaint_dropdown(ctx, was);
    walk.check(ctx, "the drop-down closed under the toasts");
    // The right-click menu over the desk, and the cursor over its rows.
    ctx.desk_ui.desktop_menu = Some((w / 3, h / 3));
    repaint(ctx);
    walk.check(ctx, "the desk menu opened");
    if let Some(panel) = desktop_menu::frame(ctx) {
        for (x, y) in rows(panel) {
            ctx.desk_ui.menu_pointer.moved(x, y);
            match desktop_menu::frame(ctx) {
                Some(panel) => repaint_part(ctx, panel),
                None => repaint(ctx),
            }
            walk.check(ctx, &format!("desk menu lit at {x},{y}"));
        }
    }
    ctx.desk_ui.desktop_menu = None;
    repaint(ctx);
    walk.check(ctx, "the desk menu closed");
    // The cursor over the bar: each icon's tooltip shown and taken away.
    for x in (0..w as i32).step_by(6) {
        for y in [4, 10, 16] {
            let tip = topbar::icon_at(ctx, x, y);
            if tip != ctx.bar_tip {
                let was = topbar::tip_rect(ctx);
                ctx.bar_tip = tip;
                repaint_tip(ctx, was);
                walk.check(ctx, &format!("the bar's tooltip at {x},{y}"));
            }
        }
    }
    toasts_up(ctx, 1);
    walk.check(ctx, "a third toast");
    // An icon dragged across the desk, under the toasts and over the menu
    // bar's height: each step repaints where it was and where it is.
    ctx.desktop_items = ["Notes", "Pictures", "budget.ods"]
        .iter()
        .map(|n| Entry { name: (*n).into(), is_dir: !n.contains('.'), children: 0 })
        .collect();
    repaint(ctx);
    walk.check(ctx, "three icons on the desk");
    ctx.desk_ui.drag_from = Some(1);
    for (x, y) in [(60, 120), (90, 150), (300, 300), (w - 40, h - 60), (w / 2, 30), (w / 2, h / 2)]
    {
        let was = desktop_icons::ghost_rect(ctx);
        ctx.desk_ui.drag_moved = true;
        (ctx.desk_ui.drag_x, ctx.desk_ui.drag_y) = (x, y);
        if let Some(now) = desktop_icons::ghost_rect(ctx) {
            let r = was.map_or(now, |was| around(was, now));
            repaint_part(ctx, r);
        }
        walk.check(ctx, &format!("the icon dragged to {x},{y}"));
    }
    (ctx.desk_ui.drag_from, ctx.desk_ui.drag_moved) = (None, false);
    repaint(ctx);
    walk.check(ctx, "the icon dropped");
    // The toasts taken down, under nothing.
    ctx.toasts.clear();
    toasts::sync_toast_layer(ctx);
    walk.check(ctx, "the toasts taken down");
    // Alt+Tab with ten windows open, pressed on through them and back,
    // shown as the handler shows it: the strip's band where it was and
    // where it is (server/repaint.rs repaint_strip).
    for i in 0..10u32 {
        let app = i as usize % SCENE_APPS.min(ctx.taskbar.open.len());
        track_window_opened(&mut ctx.taskbar, 1, 200 + i, app);
        ctx.switch.focused((200 + i, 1));
    }
    repaint(ctx);
    walk.check(ctx, "ten windows open");
    for press in 0..14 {
        let was = strip_area(ctx);
        let _ = ctx.switch.step(NOW + press, press >= 11);
        repaint_strip(ctx, was);
        assert!(strip_area(ctx).is_some(), "{w}x{h}: the strip is up at press {press}");
        walk.check(ctx, &format!("Alt+Tab press {press}"));
    }
    // Windows closed while the strip is up: it narrows, and the band it
    // leaves is drawn again with it.
    for i in (4..10u32).rev() {
        let was = strip_area(ctx);
        ctx.switch.closed((200 + i, 1));
        repaint_strip(ctx, was);
        walk.check(ctx, &format!("window {i} closed under the strip"));
    }
    walk.steps
}

#[test]
fn every_band_frame_is_the_frame_drawn_whole() {
    for (w, h) in [(1024u32, 768u32), (1920, 1080)] {
        let mut b = Backings::new((w * h) as usize);
        let mut steps = 0;
        paint_seen(w, h, |c| steps = walk(c, &mut b, w, h), |_| ());
        assert!(steps > 30, "{w}x{h}: only {steps} steps walked");
    }
}
