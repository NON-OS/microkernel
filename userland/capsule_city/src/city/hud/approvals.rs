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
//! Above the agents in Command: the sealed suites awaiting the user, the
//! one that waited longest named whole on as many lines as it takes, Y to
//! approve it and N to refuse. Y approves only a suite whose name the last
//! frame drew whole; N refuses at any time.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::sync::atomic::{AtomicBool, Ordering};

use nonos_app_skeleton::PaintBuffer;
use nonos_city::City;
use nonos_toolkit::widgets::text;

use super::style::*;

/// Whether the last frame drew the oldest suite's name whole.
static NAMED: AtomicBool = AtomicBool::new(false);

/// Whether Y may approve: the suite it would approve was last drawn whole.
pub fn named() -> bool {
    NAMED.load(Ordering::Relaxed)
}

/// Whether an answer is taken now: a refusal always, a yes only for a suite
/// named whole.
pub fn takes(yes: bool) -> bool {
    !yes || named()
}

/// A frame begins: no suite is named until the hall draws it whole.
pub fn unseen() {
    NAMED.store(false, Ordering::Relaxed);
}

/// The oldest suite's name in lines that fit the panel, `w` wide.
fn name_lines(city: &City, w: u32) -> Option<Vec<String>> {
    let suite = city.hall.pending.values().next()?;
    let room = w.saturating_sub(pad() * 2);
    Some(
        text::wrap_hard(suite, room, small())
            .into_iter()
            .map(|(a, b)| String::from(&suite[a..b]))
            .collect(),
    )
}

/// The panel's height, `w` wide: its first line, the suite's name, and the
/// keys under it; with no suite, two lines.
pub fn height(city: &City, w: u32) -> u32 {
    let n = name_lines(city, w).map_or(1, |l| l.len() as u32 + 1);
    px(12 + 20 + n * 20 + 8)
}

pub fn paint(fb: &mut PaintBuffer, city: &City, x: u32, y: u32) {
    let waiting = city.hall.pending.len();
    let (w, h) = (super::agents::width(), height(city, super::agents::width()));
    glass(fb, x, y, w, h);
    let (lx, ly) = ((x + pad()) as i32, (y + px(12)) as i32);
    let Some(lines) = name_lines(city, w) else {
        NAMED.store(false, Ordering::Relaxed);
        fb.text_ttf(lx, ly, "No sealed suite awaits you", ink(), body());
        let why = "Suites arrive when a task graph is sealed";
        fb.text_ttf(lx, ly + off(20), why, muted(), small());
        return;
    };
    fb.text_ttf(lx, ly, &format!("{waiting} sealed suite(s) awaiting you"), gold(), body());
    let mut at = ly + off(20);
    for line in &lines {
        fb.text_ttf(lx, at, line, ink(), small());
        at += off(20);
    }
    fb.text_ttf(lx, at, "Y approve  N refuse", muted(), small());
    NAMED.store(y + h <= fb.height, Ordering::Relaxed);
}
