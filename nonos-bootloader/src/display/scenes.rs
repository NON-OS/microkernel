// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! The art screens on the framebuffer. The art under its shades is painted
//! once for a scene and kept, with the last frame beside it, so a frame costs
//! its text and only what changed is written to the display. The art is
//! decoration: when it does not decode, or there is no memory to keep it, the
//! same screen is drawn on a plain ground, and the boot goes on.

extern crate alloc;
use alloc::vec::Vec;

use spin::Mutex;

use super::gop::{get_dimensions, is_initialized, put_row};
use super::look::{contrast, large};
use super::tui::canvas::Canvas;
use super::tui::nxa::decode;
use super::tui::scene::{paint, SHADE};
use super::tui::screen::{load, menu, setup, Look, Sheet};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Scene {
    Menu,
    /// The checks, and a refusal.
    Load,
    Setup,
}

impl Scene {
    fn file(self) -> &'static [u8] {
        match self {
            Scene::Menu => include_bytes!("../../assets/art/menu.nxa"),
            Scene::Load => include_bytes!("../../assets/art/load.nxa"),
            Scene::Setup => include_bytes!("../../assets/art/setup.nxa"),
        }
    }
}

struct Shown {
    scene: Scene,
    sheet: Sheet,
    /// The art under its shades; empty when the ground is plain.
    ground: Vec<u32>,
    /// What the display shows; empty when nothing is known of it.
    front: Vec<u32>,
    /// The bands the last frame drew on, over the bare ground, a bit each.
    drawn: [u64; 2],
}

static SHOWN: Mutex<Option<Shown>> = Mutex::new(None);

/// Rows drawn at a time. The largest display the art fits has 4320.
const BAND: usize = 64;

fn sheet() -> Option<Sheet> {
    if !is_initialized() {
        return None;
    }
    let (w, h) = get_dimensions();
    let look = Look { large: large(), contrast: contrast() };
    Sheet::new(i32::try_from(w).ok()?, i32::try_from(h).ok()?, look)
}

/// Whether there is a display large enough for the art screens. Without one
/// the screens are lines (term/lines.rs).
pub fn usable() -> bool {
    sheet().is_some()
}

/// `n` pixels, or none when the memory is not there.
fn pixels(n: usize) -> Vec<u32> {
    let mut px = Vec::new();
    if px.try_reserve_exact(n).is_ok() {
        px.resize(n, SHADE);
    }
    px
}

fn ground(scene: Scene, s: &Sheet) -> Vec<u32> {
    if s.look.contrast {
        return Vec::new();
    }
    let Some(art) = decode(scene.file()) else { return Vec::new() };
    let mut px = pixels((s.w * s.h) as usize);
    let size = (s.w, s.h);
    let unit = |u: i32| s.px(u);
    match scene {
        Scene::Menu => paint(&mut px, size, 0, Some(&art), menu::cover(s), &menu::SHADES, unit),
        Scene::Load => {
            paint(&mut px, size, 0, Some(&art), load::cover(s), &load::shades(s), unit);
        }
        Scene::Setup => paint(&mut px, size, 0, Some(&art), setup::cover(s), &setup::SHADES, unit),
    }
    px
}

/// Show `scene` with what `draw` puts on it. False when there is no display
/// for it, and then nothing is drawn.
pub fn show(scene: Scene, draw: impl Fn(&mut Canvas<'_>, &Sheet)) -> bool {
    let Some(s) = sheet() else { return false };
    let mut shown = SHOWN.lock();
    let (w, n) = (s.w as usize, (s.w * s.h) as usize);
    let kept = shown.take().filter(|k| k.sheet == s);
    let mut now = match kept {
        Some(k) if k.scene == scene => k,
        k => {
            /* The old ground goes before the new one comes. */
            let front = k.map(|k| k.front).unwrap_or_default();
            Shown { scene, sheet: s, ground: ground(scene, &s), front, drawn: [!0; 2] }
        }
    };
    let mut band = pixels(w * BAND);
    if band.is_empty() {
        return false;
    }
    let known = now.front.len() == n;
    if !known {
        now.front = pixels(n);
    }
    for (i, y0) in (0..s.h as usize).step_by(BAND).enumerate() {
        let (word, bit) = (i / 64 % 2, 1u64 << (i % 64));
        let at = y0 * w..(y0 * w + band.len()).min(n);
        let rows = &mut band[..at.len()];
        let art = now.ground.get(at.clone());
        let mut c = Canvas::over(w, y0, rows, art, SHADE);
        draw(&mut c, &s);
        /* A band bare now and bare before is on the display already. */
        let (touched, before) = (c.touched(), now.drawn[word] & bit != 0);
        now.drawn[word] = (now.drawn[word] & !bit) | if touched { bit } else { 0 };
        if known && !touched && !before {
            continue;
        }
        if !touched {
            match art {
                Some(g) => rows.copy_from_slice(g),
                None => rows.fill(SHADE),
            }
        }
        let mut old = now.front.get_mut(at);
        for (i, row) in rows.chunks(w).enumerate() {
            let last = old.as_deref_mut().map(|o| &mut o[i * w..(i + 1) * w]);
            let (from, to) = match &last {
                Some(l) if known => changed(l, row),
                _ => (0, w),
            };
            put_row(from as u32, (y0 + i) as u32, &row[from..to]);
            if let Some(l) = last {
                l[from..to].copy_from_slice(&row[from..to]);
            }
        }
    }
    *shown = Some(now);
    true
}

/// The span of `new` that differs from `old`.
fn changed(old: &[u32], new: &[u32]) -> (usize, usize) {
    let differs = |(a, b): (&u32, &u32)| a != b;
    match old.iter().zip(new).position(differs) {
        None => (0, 0),
        Some(from) => (from, old.iter().zip(new).rposition(differs).map_or(from, |i| i + 1)),
    }
}

/// Something else drew on the display, or its mode changed, or the loader is
/// about to leave: keep nothing.
pub fn forget() {
    *SHOWN.lock() = None;
}
