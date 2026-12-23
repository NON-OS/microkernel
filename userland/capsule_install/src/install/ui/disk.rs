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

//! The disk a step is about, never only "the disk": its name and size, its
//! bus and serial, and in one sentence what it holds and what becomes of
//! that. When something on it will be lost the whole of it stands on amber.

use alloc::format;
use alloc::string::String;

use nonos_blk_client::Disk;
use nonos_brand::screen::canvas::Canvas;
use nonos_brand::screen::ink::{width, Style};
use nonos_brand::screen::lines::flow;
use nonos_brand::screen::theme::{FG, HINT, ON_BAR, REFUSED};
use nonos_brand::screen::wrap::wrap;

use crate::install::format::bytes;

/// What becomes of what the disk holds.
pub struct Fate {
    pub says: String,
    /// Something on the disk will be lost.
    pub lost: bool,
}

/// What the disk calls itself, else its bus. A row with no disk behind it is
/// the controller.
pub fn name(d: &Disk) -> String {
    let model = d.identity.as_ref().map(|i| i.model_str()).filter(|s| !s.is_empty());
    let what = if d.missing() { "controller" } else { "disk" };
    model.map_or_else(|| format!("{} {what}", d.label()), String::from)
}

/// The same with its size.
pub fn name_and_size(d: &Disk) -> String {
    format!("{}, {}", name(d), bytes(d.bytes()))
}

/// The bus, the serial or, without one, where the disk is attached, and a
/// block size that is not the usual 512 bytes.
pub fn place(d: &Disk) -> String {
    let mut s = String::from(d.label());
    match d.identity.as_ref().map(|i| i.serial_str()).filter(|s| !s.is_empty()) {
        Some(serial) => s.push_str(&format!(", serial {serial}")),
        None => s.push_str(&format!(", {}, no serial", d.port())),
    }
    if d.block > 512 {
        s.push_str(&format!(", {}-byte blocks", d.block));
    }
    s
}

/// The disk at the top of the body, over what `fate` says; returns the y
/// below it.
pub fn block(cv: &mut Canvas, d: &Disk, fate: &Fate) -> u32 {
    let l = cv.l;
    let lines = [
        (name_and_size(d), Style::Lead, FG),
        (place(d), Style::Hint, HINT),
        (fate.says.clone(), Style::Strong, FG),
    ];
    let mut y = l.body_y;
    if fate.lost {
        let tall = |(s, how, _): &(String, Style, u32)| {
            wrap(s, l.col_w, |s| width(&l, s, *how)).len() as u32 * how.step(&l)
        };
        let h = lines.iter().map(tall).sum::<u32>() + 2 * l.pad;
        cv.fill(l.col_x.saturating_sub(l.reach), y, l.col_w + 2 * l.reach, h, REFUSED);
        y += l.pad;
    }
    for (s, how, colour) in &lines {
        let colour = if fate.lost { ON_BAR } else { *colour };
        y = flow(cv, (l.col_x, y), l.col_w, s, *how, colour);
    }
    y + if fate.lost { l.pad } else { 0 }
}
