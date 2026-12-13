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
//! The display of a frame: every panel the mode and the choices of the user call
//! for, over the city.

use nonos_app_skeleton::PaintBuffer;
use nonos_city::{City, Stats};

use super::agora::{self, AgoraView};
use super::state::{Hud, Slider};
use super::style::{margin, px, small, MUTED};
use super::{
    agents, fault, legend, numbers, proofs, receipt, recordings, slider, spectate, street, top,
    work,
};
use crate::city::mode::Mode;

pub fn paint(
    fb: &mut PaintBuffer,
    hud: &Hud,
    stats: &Stats,
    city: &City,
    slider: &Slider,
    agora: Option<&AgoraView>,
    now: u64,
) {
    let work = hud.mode == Mode::Work;
    if work {
        work::paint(fb, city, hud.replaying.is_some());
    }
    top::paint(fb, hud.mode);
    slider::paint(fb, slider.playhead, slider.bounds, slider.label, hud.replaying.is_some());
    if !work {
        numbers::paint(fb, stats);
    }
    match hud.mode {
        Mode::Work | Mode::Watch => {}
        Mode::Command => agents::paint(fb, city, hud.picked),
        Mode::Spectate => spectate::paint(fb, city, hud.replaying.is_some()),
        Mode::Street => street::paint(fb, city, hud),
    }
    if hud.legend {
        legend::paint(fb);
    }
    if let Some(view) = agora {
        agora::paint(fb, view);
    }
    if let Some(picked) = hud.receipt {
        receipt::paint(fb, city, &hud.checks, picked);
    }
    if hud.proofs {
        proofs::paint(fb, city);
    }
    if let Some((names, picked)) = &hud.recordings {
        recordings::list(fb, names, *picked);
    }
    if let (Some(name), false) = (&hud.replaying, work) {
        recordings::banner(fb, name);
    }
    if let Some(f) = hud.faults.shown(now) {
        fault::paint(fb, f, hud.faults.count);
    }
    let keys = "W Work   Q City   C Command   S Spectate   A Agora   K Receipt   I Proofs   L Legend   R Recordings   Z Still   Esc Close";
    let keys = alloc::format!("{keys}   D Look: {}", hud.look);
    let y = fb.height.saturating_sub(margin() + px(14)) as i32;
    fb.text_ttf(margin() as i32, y, &keys, MUTED, small());
}
