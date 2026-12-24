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
//! The Agora panel, on A: the address of this city to give out, whether it is on
//! the mixnet, whether its user lets others visit, the peers heard from
//! with the picked one framed and how far a visit to it has come, and the
//! message being written.

use alloc::format;
use alloc::string::String;

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::paint::{measure_ttf, measure_ttf_mono};

use super::style::*;

const WIDTH: u32 = 420;
const ROW: u32 = 20;
const SHOWN: usize = 8;

/// What the panel's keys do, at its foot.
pub const ACTS: &str = "P paste  G greet  V visit  M message  O open or close";

/// The width of the panel at the scale of the display.
pub fn width() -> u32 {
    px(WIDTH)
}

/// One peer as the panel shows it.
pub struct PeerLine {
    pub name: String,
    pub records: u64,
    /// Records of its log proven so far by a visit, or None if not visited.
    pub proven: Option<u64>,
    pub refused: bool,
}

/// What the panel shows of the Agora.
pub struct AgoraView<'a> {
    pub address: Option<String>,
    pub status: &'a str,
    pub open: bool,
    pub peers: &'a [PeerLine],
    pub picked: usize,
    pub draft: Option<&'a str>,
}

pub fn peer_line(p: &PeerLine) -> String {
    let name = if p.name.is_empty() { "unnamed city" } else { p.name.as_str() };
    match (p.refused, p.proven) {
        (true, _) => format!("{name}  keeps its log closed"),
        (false, Some(n)) => format!("{name}  {n} of {} records proven", p.records),
        (false, None) => format!("{name}  {} records", p.records),
    }
}

/// Where the panel stands, how wide it is, how many peers its list shows
/// and how many characters of the address go on a line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Place {
    pub y: u32,
    pub width: u32,
    pub rows: usize,
    pub per_line: usize,
    /// The lines the address is given.
    pub address_lines: usize,
    /// Whether the words over the address stand on the title's line.
    pub joined: bool,
}

/// The words over the address.
pub const LABEL: &str = "This city's address, to give to a person:";

/// What the panel says where the city has no address yet.
const NONE: &str = "none yet";

/// The characters of the address on a line of the usual panel.
const PER_LINE: usize = 48;

/// The height of the panel as placed.
pub fn height(at: &Place) -> u32 {
    let label = if at.joined { 8 } else { 26 };
    pad() * 2 + px(60 + label + 16 * at.address_lines as u32 + ROW * at.rows.max(1) as u32 + 44)
}

/// Where the words over the address start on the title's line, after the
/// status.
fn label_x(status: &str) -> i32 {
    off(60) + measure_ttf(status, small()) + off(24)
}

/// Where the panel stands, for an address of `address` characters. It
/// stands under the city card where it can; where the text is large it rises
/// to stand clear of the slider, then shows fewer peers at a time, and where
/// it would meet the slider even so, it widens to the window so the address
/// takes fewer lines.
pub fn place(window_w: u32, window_h: u32, v: &AgoraView) -> Place {
    let peers = v.peers.len();
    let address = v.address.as_deref().unwrap_or(NONE).len();
    let floor = super::room::floor(window_w, window_h);
    let usual = margin() + px(104);
    let most = peers.clamp(1, SHOWN);
    let wide = window_w.saturating_sub(2 * margin());
    let mut last = None;
    let narrow = width();
    for across in [narrow, wide.max(narrow)] {
        let (per_line, address_lines) = if across == narrow {
            (PER_LINE, 4)
        } else {
            let room = across.saturating_sub(2 * pad()) as i32;
            let mut fit = (1..=PER_LINE).rev().map(|k| 2 * k);
            let fit = fit.find(|&k| measure_ttf_mono(&"0".repeat(k), small()) <= room);
            let per_line = fit.unwrap_or(PER_LINE);
            (per_line, address.div_ceil(per_line).max(1))
        };
        let room = across.saturating_sub(2 * pad()) as i32;
        let joined = across != narrow && label_x(v.status) + measure_ttf(LABEL, small()) <= room;
        for rows in (1..=most).rev() {
            let mut place = Place { y: 0, width: across, rows, per_line, address_lines, joined };
            let tall = height(&place);
            place.y = usual.min(floor.saturating_sub(tall)).max(margin());
            if place.y + tall <= floor {
                return place;
            }
            last = Some(place);
        }
    }
    last.expect("a place tried")
}

/// The first peer the list shows: from the top, until the picked one would
/// fall below it.
pub fn first(peers: usize, rows: usize, picked: usize) -> usize {
    let picked = picked.min(peers.saturating_sub(1));
    (picked + 1).saturating_sub(rows)
}

/// The keys at the panel's foot; where the list shows only some peers, it
/// says which.
pub fn keys(peers: usize, rows: usize, first: usize) -> String {
    if peers <= rows {
        return String::from("Up, Down to pick  A closes");
    }
    let last = (first + rows).min(peers);
    if last == first + 1 {
        return format!("Up, Down to pick: {last} of {peers}  A closes");
    }
    format!("Up, Down to pick: {} to {last} of {peers}  A closes", first + 1)
}

pub fn paint(fb: &mut PaintBuffer, v: &AgoraView) {
    let hex = v.address.as_deref().unwrap_or(NONE);
    let at = place(fb.width, fb.height, v);
    let (y, shown) = (at.y, at.rows);
    let from = first(v.peers.len(), shown, v.picked);
    let h = height(&at);
    let x = margin();
    glass(fb, x, y, at.width, h);
    let (lx, mut ly) = ((x + pad()) as i32, (y + pad()) as i32);
    fb.text_ttf(lx, ly, "Agora", INK, body());
    fb.text_ttf(lx + off(60), ly + off(2), v.status, MUTED, small());
    if at.joined {
        fb.text_ttf(lx + label_x(v.status), ly + off(2), LABEL, MUTED, small());
        ly += off(6);
    } else {
        ly += off(24);
        fb.text_ttf(lx, ly, LABEL, MUTED, small());
    }
    // The address is hex, one byte a character, so it breaks anywhere.
    let per = at.per_line;
    for (i, from) in (0..hex.len()).step_by(per).enumerate() {
        let part = &hex[from..(from + per).min(hex.len())];
        fb.text_ttf_mono(lx, ly + off(18 + i as i32 * 16), part, ACCENT, small());
    }
    ly += off(26 + 16 * at.address_lines as i32);
    let (gate, colour) =
        if v.open { ("Open to visitors", SEALED) } else { ("Closed to visitors", EMBER) };
    chip_filled(fb, lx as u32, ly as u32, gate, colour);
    ly += off(34);
    if v.peers.is_empty() {
        fb.text_ttf(lx, ly, "No peer yet: P pastes an address", MUTED, small());
    }
    for (row, (i, p)) in v.peers.iter().enumerate().skip(from).take(shown).enumerate() {
        let ry = ly + off(row as i32 * ROW as i32);
        if i == v.picked {
            fb.fill_round(
                x + px(6),
                ry as u32 - px(3),
                at.width - px(12),
                px(ROW - 2),
                px(6),
                SELECT,
            );
        }
        fb.text_ttf(lx, ry, &peer_line(p), INK, small());
    }
    let foot = (y + h - pad() - px(34)) as i32;
    match v.draft {
        Some(d) => fb.text_ttf(lx, foot, &format!("To the picked city: {d}_"), WARM, small()),
        None => fb.text_ttf(lx, foot, ACTS, MUTED, small()),
    };
    let keys = keys(v.peers.len(), shown, from);
    fb.text_ttf(lx, foot + off(18), &keys, MUTED, small());
}
