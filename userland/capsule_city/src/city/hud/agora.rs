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
//! the mixnet, whether its owner lets others visit, the peers heard from
//! with the picked one framed and how far a visit to it has come, and the
//! message being written.

use alloc::format;
use alloc::string::String;

use nonos_app_skeleton::PaintBuffer;

use super::style::*;

const WIDTH: u32 = 420;
const ROW: u32 = 20;
const SHOWN: usize = 8;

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

fn peer_line(p: &PeerLine) -> String {
    let name = if p.name.is_empty() { "unnamed city" } else { p.name.as_str() };
    match (p.refused, p.proven) {
        (true, _) => format!("{name}  keeps its log closed"),
        (false, Some(n)) => format!("{name}  {n} of {} records proven", p.records),
        (false, None) => format!("{name}  {} records", p.records),
    }
}

pub fn paint(fb: &mut PaintBuffer, v: &AgoraView) {
    let shown = v.peers.len().min(SHOWN);
    let h = pad() * 2 + px(150 + ROW * shown.max(1) as u32 + 44);
    let x = margin();
    let y = margin() + px(104);
    glass(fb, x, y, width(), h);
    let (lx, mut ly) = ((x + pad()) as i32, (y + pad()) as i32);
    fb.text_ttf(lx, ly, "Agora", INK, body());
    fb.text_ttf(lx + off(60), ly + off(2), v.status, MUTED, small());
    ly += off(24);
    fb.text_ttf(lx, ly, "This city's address, to give to a person:", MUTED, small());
    let hex = v.address.as_deref().unwrap_or("none yet");
    // The address is hex, one byte a character, so it breaks anywhere.
    for (i, at) in (0..hex.len()).step_by(48).enumerate() {
        let part = &hex[at..(at + 48).min(hex.len())];
        fb.text_ttf_mono(lx, ly + off(18 + i as i32 * 16), part, ACCENT, small());
    }
    ly += off(90);
    let (gate, colour) =
        if v.open { ("Open to visitors", SEALED) } else { ("Closed to visitors", EMBER) };
    chip_filled(fb, lx as u32, ly as u32, gate, colour);
    ly += off(34);
    if v.peers.is_empty() {
        fb.text_ttf(lx, ly, "No peer yet: P pastes an address", MUTED, small());
    }
    for (i, p) in v.peers.iter().enumerate().take(shown) {
        let ry = ly + off(i as i32 * ROW as i32);
        if i == v.picked {
            fb.fill_round(
                x + px(6),
                ry as u32 - px(3),
                width() - px(12),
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
        None => fb.text_ttf(
            lx,
            foot,
            "P paste  G greet  V visit  M message  O open or close",
            MUTED,
            small(),
        ),
    };
    fb.text_ttf(lx, foot + off(18), "Up, Down to pick  A closes", MUTED, small());
}
