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
use super::style::{margin, muted, scrim, small};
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
    super::approvals::unseen();
    let work = hud.mode == Mode::Work;
    if work {
        unscoped();
        super::style::scoped(false);
        work::paint(fb, city, hud.replaying.is_some(), hud.page);
        super::style::scoped(true);
    }
    let usual = super::room::fits_usual(fb, city, hud);
    // The Work view laid on pages shows the modes on its first page (work/frame.rs).
    if usual && (!work || work::fits(fb)) {
        unscoped();
        top::paint(fb, hud.mode);
    }
    unscoped();
    slider::paint(fb, slider.playhead, slider.bounds, slider.label, hud.replaying.is_some());
    if usual {
        if !work {
            unscoped();
            numbers::paint(fb, stats);
        }
        unscoped();
        match hud.mode {
            Mode::Work | Mode::Watch => {}
            Mode::Command => agents::paint(fb, city, hud.picked),
            Mode::Spectate => spectate::paint(fb, city, hud.replaying.is_some()),
            Mode::Street => street::paint(fb, city, hud),
        }
        if hud.legend {
            unscoped();
            legend::paint(fb);
        }
    } else {
        unscoped();
        super::room::paint(fb, city, hud, stats);
    }
    // An overlay stands over a scrim across the window, so a panel it would
    // cover part of recedes behind it rather than showing words cut at its
    // edge: in a small window or at a large size the overlays meet the head,
    // the slider and the numbers, which showed as slivers round them.
    let overlay =
        agora.is_some() || hud.receipt.is_some() || hud.proofs || hud.recordings.is_some();
    if overlay {
        fb.fill_rect(0, 0, fb.width, fb.height, scrim());
    }
    if let Some(view) = agora {
        unscoped();
        agora::paint(fb, view);
    }
    if let Some(picked) = hud.receipt {
        unscoped();
        receipt::paint(fb, city, &hud.checks, (picked, hud.sheet));
    }
    if hud.proofs {
        unscoped();
        proofs::paint(fb, city, hud.sheet);
    }
    if let Some((names, picked)) = &hud.recordings {
        unscoped();
        recordings::list(fb, names, *picked);
    }
    if let (Some(name), false, true) = (&hud.replaying, work, usual) {
        unscoped();
        recordings::banner(fb, name);
    }
    if let Some(f) = hud.faults.shown(now) {
        unscoped();
        fault::paint(fb, f, hud.faults.count);
    }
    unscoped();
    let keys = super::keys::lines(fb.width, hud.look);
    for (line, y) in keys.iter().zip(super::keys::tops(fb.height, keys.len())) {
        fb.text_ttf(margin() as i32, y as i32, line, muted(), small());
    }
}

/// No panel named for the text that follows (toolkit text/watch.rs).
fn unscoped() {
    nonos_toolkit::text::watch::panel(None);
}
