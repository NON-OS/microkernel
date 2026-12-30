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

//! One message bubble laid out to a width: its lines, author, time and status.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use nonos_app_skeleton::measure_ttf;

use super::fit::wrap;
use super::metrics::{body_px, small_px, Metrics, LINE, PAD, SMALL_LINE};
use crate::proto::item::{clock, Item};
use crate::proto::picture::{fit, Picture};
use crate::proto::status::Status;

pub struct Bubble {
    pub lines: Vec<String>,
    pub author: String,
    pub meta: String,
    pub sent: bool,
    pub failed: bool,
    pub w: u32,
    pub h: u32,
    /// The size a picture is drawn at, above the lines.
    pub pic: Option<(u32, u32)>,
}

/// The tallest a picture is drawn, before scaling.
const PIC_H: u32 = 240;

pub(super) fn width(text: &str, px: f32) -> u32 {
    measure_ttf(text, px).max(0) as u32
}

pub fn layout(item: &Item, max_w: u32, m: Metrics) -> Bubble {
    let pad = m.px(PAD);
    let text = match &item.file {
        Some(f) if item.text.is_empty() => crate::model::files::file_line(f),
        Some(f) => format!("{}\n{}", crate::model::files::file_line(f), item.text),
        None => item.text.clone(),
    };
    let text = match &item.preview {
        Some(Picture::Refused(why)) if text.is_empty() => String::from(*why),
        Some(Picture::Refused(why)) => format!("{why}\n{text}"),
        _ => text,
    };
    let room = max_w.saturating_sub(2 * pad).max(1);
    let pic = match &item.preview {
        Some(Picture::Shown { w, h, .. }) => Some(fit(*w, *h, room, m.px(PIC_H))),
        _ => None,
    };
    let lines = wrap(&text, body_px(), room);
    let timed = if item.timed { "  disappears" } else { "" };
    let meta = match item.status.label() {
        "" => format!("{}{timed}", clock(&item.ts)),
        said => format!("{}  {said}{timed}", clock(&item.ts)),
    };
    let author = if item.sent { String::new() } else { item.author.clone() };
    let widest = lines.iter().map(|l| width(l, body_px())).max().unwrap_or(0);
    let inner = widest.max(width(&meta, small_px())).max(width(&author, small_px()));
    let inner = inner.max(pic.map_or(0, |p| p.0));
    let head = if author.is_empty() { 0 } else { m.px(SMALL_LINE) };
    let pic_h = pic.map_or(0, |p| p.1 + pad);
    let h = 2 * pad + head + pic_h + lines.len() as u32 * m.px(LINE) + m.px(SMALL_LINE);
    let failed = item.status == Status::Failed;
    Bubble { lines, author, meta, sent: item.sent, failed, w: (inner + 2 * pad).min(max_w), h, pic }
}
