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
use alloc::vec::Vec;

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::paint::{measure_ttf, measure_ttf_mono};

use super::style::*;
use super::words::{lines, wrap};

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
    /// The panel's page: 0 the peers, 1 the address where it stands apart.
    pub page: u8,
}

pub fn peer_line(p: &PeerLine) -> String {
    let (name, holds) = peer_words(p);
    format!("{name}  {holds}")
}

/// A peer's name, and what the panel says it holds.
fn peer_words(p: &PeerLine) -> (&str, String) {
    let name = if p.name.is_empty() { "unnamed city" } else { p.name.as_str() };
    let holds = match (p.refused, p.proven) {
        (true, _) => String::from("keeps its log closed"),
        (false, Some(n)) => format!("{n} of {} records proven", p.records),
        (false, None) => format!("{} records", p.records),
    };
    (name, holds)
}

/// The lines of a peer in a list `room` wide: one where it fits, else its
/// name over what it holds.
pub fn peer_lines(p: &PeerLine, room: i32) -> Vec<String> {
    let line = peer_line(p);
    if measure_ttf(&line, small()) <= room {
        return alloc::vec![line];
    }
    let (name, holds) = peer_words(p);
    let mut out = wrap(name, room);
    out.extend(wrap(&holds, room));
    out
}

/// How many lines each peer takes in a panel `across` wide.
fn heights(peers: &[PeerLine], across: u32) -> Vec<usize> {
    let room = across.saturating_sub(2 * pad()) as i32;
    peers.iter().map(|p| peer_lines(p, room).len()).collect()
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
    /// Whether the gate's chip stands at the end of the title's line.
    pub chip_up: bool,
    /// The lines of the panel's foot: what its keys do, then how to pick.
    pub foot_lines: usize,
    /// Where the window has no room for the address with the peers, the
    /// lines of the words saying it is on the panel's second page; else 0.
    pub apart: usize,
}

/// The words standing for the address where it is on the second page.
pub const APART: &str = "This city's address is on page 2: Page Down shows it";

/// The words under the address on the second page.
pub const BACK: &str = "Page Up returns to the peers  A closes";

/// The words over the address.
pub const LABEL: &str = "This city's address, to give to a person:";

/// What the panel says where the city has no address yet.
const NONE: &str = "none yet";

/// The characters of the address on a line of the usual panel.
const PER_LINE: usize = 48;

/// How far under the title the address starts, logical.
fn address_off(at: &Place) -> u32 {
    if at.apart > 0 {
        return 24 + 18 * at.apart as u32;
    }
    match (at.joined, at.chip_up) {
        (false, _) => 42,
        (true, false) => 24,
        (true, true) => 32,
    }
}

/// How far under the title the list of peers starts, logical.
fn peers_off(at: &Place) -> u32 {
    let chip = if at.chip_up { 0 } else { 34 };
    address_off(at) + 16 * at.address_lines as u32 + 8 + chip
}

/// The height of the panel as placed.
pub fn height(at: &Place) -> u32 {
    let foot = 8 + 18 * at.foot_lines as u32;
    pad() * 2 + px(peers_off(at) + 2 + ROW * at.rows.max(1) as u32 + foot)
}

/// The longest line of how to pick that the foot can show.
fn longest_keys() -> String {
    keys(PEERS_MOST, 1, PEERS_MOST - 3)
}

/// As many peers as the Agora keeps (city_agora PEERS_MAX).
const PEERS_MOST: usize = 32;

/// The lines of the foot in a panel `room` wide: what the keys do, then how
/// to pick, each broken at spaces where it has no room on one line.
fn foot_lines(room: i32) -> usize {
    lines(ACTS, room).len() + lines(&longest_keys(), room).len()
}

/// The words on the gate's chip.
fn gate(open: bool) -> (&'static str, u32) {
    if open {
        ("Open to visitors", ok_ink())
    } else {
        ("Closed to visitors", ember())
    }
}

/// The width of the gate's chip, as style.rs draws it.
fn chip_w(open: bool) -> i32 {
    measure_ttf(gate(open).0, small()) + off(20)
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
    let address = v.address.as_deref().unwrap_or(NONE).len();
    // Over the slider where it can stand there; else under the keys alone.
    let over_keys = window_h.saturating_sub(margin() + px(super::keys::band(window_w)));
    let floors = [super::room::floor(window_w, window_h), over_keys];
    let usual = margin() + px(104);
    let wide = window_w.saturating_sub(2 * margin());
    let mut last = None;
    // In a window narrower than the panel, the panel is as wide as the window.
    let narrow = width().min(wide);
    let tries = floors.into_iter().flat_map(|f| [(f, narrow), (f, wide.max(narrow))]);
    // The address stands apart, on a second page, only where nothing else fits.
    let tries = tries.clone().map(|t| (t, false)).chain(tries.map(|t| (t, true)));
    for ((floor, across), apart) in tries {
        let (per_line, address_lines) = if across == width() {
            (PER_LINE, 4)
        } else {
            let per_line = per_line(across);
            (per_line, address.div_ceil(per_line).max(1))
        };
        let room = across.saturating_sub(2 * pad()) as i32;
        let label_end = label_x(v.status) + measure_ttf(LABEL, small());
        let joined = !apart && across != width() && across == wide && label_end <= room;
        let chip_up = joined && label_end + off(24) + chip_w(v.open) <= room;
        let (address_lines, apart) =
            if apart { (0, lines(APART, room).len()) } else { (address_lines, 0) };
        let tallest = heights(v.peers, across).into_iter().max().unwrap_or(1);
        let most =
            heights(v.peers, across).iter().sum::<usize>().clamp(tallest, SHOWN.max(tallest));
        for rows in (tallest..=most).rev() {
            let foot_lines = foot_lines(room);
            let mut place = Place {
                y: 0,
                width: across,
                rows,
                per_line,
                address_lines,
                joined,
                chip_up,
                foot_lines,
                apart,
            };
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

/// The peers the list shows, the first and how many, where each takes the
/// lines in `heights` and the list has `rows` lines: from the top, until the
/// picked one would fall below it, then as many after it as there is room.
pub fn window(heights: &[usize], rows: usize, picked: usize) -> (usize, usize) {
    if heights.is_empty() {
        return (0, 0);
    }
    let picked = picked.min(heights.len() - 1);
    let mut first = picked;
    let mut used = heights[picked];
    while first > 0 && used + heights[first - 1] <= rows {
        first -= 1;
        used += heights[first];
    }
    // Any room left goes to the peers after it.
    let mut end = picked + 1;
    while end < heights.len() && used + heights[end] <= rows {
        used += heights[end];
        end += 1;
    }
    (first, end - first)
}

/// The keys at the panel's foot; where the list shows only some of the
/// `peers`, `shown` of them from `first`, it says which.
pub fn keys(peers: usize, shown: usize, first: usize) -> String {
    if peers <= shown {
        return String::from("Up, Down to pick  A closes");
    }
    let last = (first + shown).min(peers);
    if last == first + 1 {
        return format!("Up, Down to pick: {last} of {peers}  A closes");
    }
    format!("Up, Down to pick: {} to {last} of {peers}  A closes", first + 1)
}

/// The message being written, as its line shows it: whole where it fits,
/// else its end, where the typing is, from the start of a word, after "...".
pub fn draft_line(draft: &str, room: i32) -> String {
    let whole = format!("To the picked city: {draft}_");
    if measure_ttf(&whole, small()) <= room {
        return whole;
    }
    let starts = draft.match_indices(' ').map(|(at, _)| at + 1);
    for at in starts {
        let end = format!("To the picked city: ...{}_", &draft[at..]);
        if measure_ttf(&end, small()) <= room {
            return end;
        }
    }
    // The last word alone has no room: its end, a character at a time.
    let mut at = draft.len();
    let mut best = String::from("To the picked city: ..._");
    while at > 0 {
        at -= 1;
        while !draft.is_char_boundary(at) {
            at -= 1;
        }
        let end = format!("To the picked city: ...{}_", &draft[at..]);
        if measure_ttf(&end, small()) > room {
            break;
        }
        best = end;
    }
    best
}

/// How many characters of the address go on a line of a panel `across` wide.
fn per_line(across: u32) -> usize {
    let room = across.saturating_sub(2 * pad()) as i32;
    let mut fit = (1..=PER_LINE).rev().map(|k| 2 * k);
    fit.find(|&k| measure_ttf_mono(&"0".repeat(k), small()) <= room).unwrap_or(2)
}

/// The address's own page, where it stands apart: its place, its lines and
/// the words over and under it.
pub struct AddressPage {
    pub y: u32,
    pub width: u32,
    pub height: u32,
    pub label: Vec<String>,
    pub address: Vec<String>,
    pub back: Vec<String>,
}

/// The second page of a panel placed as `at`, for the address `hex`.
pub fn address_page(at: &Place, hex: &str) -> AddressPage {
    let room = at.width.saturating_sub(2 * pad()) as i32;
    let per = per_line(at.width);
    let address = hex.as_bytes().chunks(per).map(|c| String::from_utf8_lossy(c).into()).collect();
    let (label, back) = (lines(LABEL, room), lines(BACK, room));
    let mut page = AddressPage { y: at.y, width: at.width, height: 0, label, address, back };
    let words = 24 + 18 * page.label.len() as u32 + 16 * page.address.len() as u32;
    page.height = pad() * 2 + px(words + 8 + 18 * page.back.len() as u32);
    page
}

fn paint_address(fb: &mut PaintBuffer, v: &AgoraView, page: &AddressPage) {
    let (x, y) = (margin(), page.y);
    glass(fb, x, y, page.width, page.height);
    let (lx, mut ly) = ((x + pad()) as i32, (y + pad()) as i32);
    fb.text_ttf(lx, ly, "Agora", ink(), body());
    fb.text_ttf(lx + off(60), ly + off(2), v.status, muted(), small());
    ly += off(24);
    for line in &page.label {
        fb.text_ttf(lx, ly, line, muted(), small());
        ly += off(18);
    }
    for line in &page.address {
        fb.text_ttf_mono(lx, ly, line, accent(), small());
        ly += off(16);
    }
    ly += off(8);
    for line in &page.back {
        fb.text_ttf(lx, ly, line, muted(), small());
        ly += off(18);
    }
}

pub fn paint(fb: &mut PaintBuffer, v: &AgoraView) {
    let hex = v.address.as_deref().unwrap_or(NONE);
    let at = place(fb.width, fb.height, v);
    if at.apart > 0 && v.page == 1 {
        paint_address(fb, v, &address_page(&at, hex));
        return;
    }
    let y = at.y;
    let room = at.width.saturating_sub(2 * pad()) as i32;
    let (from, shown) = window(&heights(v.peers, at.width), at.rows, v.picked);
    let h = height(&at);
    let x = margin();
    glass(fb, x, y, at.width, h);
    let (lx, mut ly) = ((x + pad()) as i32, (y + pad()) as i32);
    fb.text_ttf(lx, ly, "Agora", ink(), body());
    fb.text_ttf(lx + off(60), ly + off(2), v.status, muted(), small());
    if at.apart > 0 {
        for (i, line) in lines(APART, room).iter().enumerate() {
            fb.text_ttf(lx, ly + off(24 + 18 * i as i32), line, muted(), small());
        }
    } else if at.joined {
        fb.text_ttf(lx + label_x(v.status), ly + off(2), LABEL, muted(), small());
    } else {
        fb.text_ttf(lx, ly + off(24), LABEL, muted(), small());
    }
    let (words, colour) = gate(v.open);
    if at.chip_up {
        let cx = lx + room - chip_w(v.open);
        chip_filled(fb, cx as u32, (ly - off(4)) as u32, words, colour);
    }
    // The address is hex, one byte a character, so it breaks anywhere.
    let per = at.per_line;
    let top = ly + off(address_off(&at) as i32);
    let hex_shown = if at.apart > 0 { 0 } else { hex.len() };
    for (i, from) in (0..hex_shown).step_by(per).enumerate() {
        let part = &hex[from..(from + per).min(hex.len())];
        fb.text_ttf_mono(lx, top + off(i as i32 * 16), part, accent(), small());
    }
    if !at.chip_up {
        let cy = top + off(16 * at.address_lines as i32 + 8);
        chip_filled(fb, lx as u32, cy as u32, words, colour);
    }
    ly += off(peers_off(&at) as i32);
    if v.peers.is_empty() {
        fb.text_ttf(lx, ly, "No peer yet: P pastes an address", muted(), small());
    }
    let mut row = 0;
    for (i, p) in v.peers.iter().enumerate().skip(from).take(shown) {
        let lines = peer_lines(p, room);
        let ry = ly + off(row as i32 * ROW as i32);
        if i == v.picked {
            let tall = px(ROW * lines.len() as u32 - 2);
            fb.fill_round(x + px(6), ry as u32 - px(3), at.width - px(12), tall, px(6), select());
        }
        for (k, line) in lines.iter().enumerate() {
            fb.text_ttf(lx, ry + off(k as i32 * ROW as i32), line, ink(), small());
        }
        row += lines.len();
    }
    let foot = (y + h - pad() - px(18 * at.foot_lines as u32 - 2)) as i32;
    let acts = match v.draft {
        Some(d) => alloc::vec![draft_line(d, room)],
        None => lines(ACTS, room),
    };
    let keys = lines(&keys(v.peers.len(), shown, from), room);
    // The keys stand at the foot's last lines, what the keys do over them.
    let keys_top = foot + off(18 * lines(ACTS, room).len() as i32);
    for (i, line) in acts.iter().enumerate() {
        fb.text_ttf(
            lx,
            foot + off(18 * i as i32),
            line,
            if v.draft.is_some() { warm() } else { muted() },
            small(),
        );
    }
    for (i, line) in keys.iter().enumerate() {
        fb.text_ttf(lx, keys_top + off(18 * i as i32), line, muted(), small());
    }
}
