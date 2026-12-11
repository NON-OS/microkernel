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
//! A frame: the moment the slider stands at, from the live tape, from the
//! recording being replayed, or in Spectate from the city of the picked
//! peer as far as its seals prove, drawn through the renderer, or in
//! Street as the owner stretch of the street in the art of the terminal, and
//! the display over it.

use city_scene::scene::BELOW;
use city_scene::{Owner, Scene};
use nonos_app_skeleton::PaintBuffer;
use nonos_city::recorder::Bounds;
use nonos_city::{City, Frame, Stats};

use alloc::vec::Vec;

use super::app::CityApp;
use super::fault::Fault;
use super::hud::{self, AgoraView, PeerLine, Slider};
use super::mode::Mode;

/// Why a frame was refused: the window handed over fewer pixels than its size.
const TOO_FEW_PIXELS: &str = "the window's pixels are fewer than its size";
/// Why a frame was not drawn: its backdrop layer did not fit in the heap.
const NO_ROOM: &str = "a frame this size does not fit in the City's memory";

pub fn paint(app: &mut CityApp, fb: &mut PaintBuffer) {
    let (w, h, stride) = (fb.width, fb.height, fb.stride_words as usize);
    let now = app.now;
    let visiting = match app.hud.mode {
        Mode::Spectate => app.square.agora.peers.get(app.square.picked).map(|p| p.log_id),
        _ => None,
    };
    let lines = peer_lines(app);
    let address = app.square.agora.me.map(|a| a.to_hex());
    let draft = app.square.draft.clone();
    let (status, open, picked, panel) =
        (app.square.status, app.square.agora.open, app.square.picked, app.square.panel);
    let (visited, agora) = (&mut app.square.visited, &app.square.agora);
    let faults = &mut app.hud.faults;
    let peer_city =
        visiting.and_then(|id| faults.note(now, visited.city(agora, id), Fault::Fold).flatten());
    let (city, at, playhead, bounds, label) = match (peer_city, &mut app.replay) {
        (Some(city), _) => {
            let b = Bounds { clock: now, first: city.t_ms, end: city.t_ms };
            (city, city.t_ms, nonos_city::recorder::Playhead::Live, b, "Visiting, read-only")
        }
        (None, Some((r, tl))) => {
            let (first, end) = r.tape.span();
            let b = Bounds { clock: now, first, end };
            let log = r.logs.last().map_or(&[][..], |l| &l[..]);
            tl.playhead.settle(b);
            let playhead = tl.playhead;
            let (city, at) = tl.city(&r.tape, log, b);
            (city, at, playhead, b, "Recording")
        }
        (None, None) => {
            let b = app.live_bounds();
            app.timeline.playhead.settle(b);
            let playhead = app.timeline.playhead;
            let (city, at) = app.timeline.city(&app.tape, app.log.bytes(), b);
            (city, at, playhead, b, "This machine")
        }
    };
    let mut marks = None;
    if app.hud.mode == Mode::Street {
        let (scene, owner) = (&mut app.scene, &app.feet.owner);
        marks = Some(street(scene, owner, city, at, fb.pixels, stride, (w as usize, h as usize)));
    } else {
        match Frame::new(fb.pixels, stride, w, h) {
            Some(mut frame) => {
                if app.renderer.render(city, at, &mut frame).is_err() {
                    app.hud.faults.raise(now, Fault::Paint(NO_ROOM));
                }
            }
            None => app.hud.faults.raise(now, Fault::Paint(TOO_FEW_PIXELS)),
        }
    }
    let slider = Slider { playhead, bounds, label };
    let view = AgoraView { address, status, open, peers: &lines, picked, draft: draft.as_deref() };
    let agora = panel.then_some(&view);
    if let Some(marks) = marks {
        hud::paint_tags(fb, city, &marks, app.hud.picked);
    }
    hud::paint(fb, &app.hud, &Stats::of(city), city, &slider, agora, app.now);
    if app.hud.mode == Mode::Street {
        hud::paint_map(fb, city, &app.scene, &app.feet.owner, app.hud.picked);
    }
}

/// Street: the scene drawn at the largest whole scale that keeps it at
/// least 240 street pixels tall, centred, its catwalk over the panels at
/// the foot of the screen; and where the marker shows of each agent.
fn street(
    scene: &mut Scene,
    owner: &Owner,
    city: &City,
    at: u64,
    px: &mut [u32],
    stride: usize,
    (w, h): (usize, usize),
) -> Vec<(i32, i32, usize)> {
    let k = (h / 240).max(2);
    let (sw, sh) = (w / k, h / k);
    scene.below = BELOW + hud::foot() as i64 / k as i64;
    scene.render(city, at, owner, sw, sh);
    let o = ((w - sw * k) / 2, (h - sh * k) / 2);
    scene.canvas.present(px, stride, (w, h), o, k);
    let on = |v: i64, o: usize| (o as i64 + v * k as i64) as i32;
    scene.marks().into_iter().map(|(x, y, i)| (on(x, o.0), on(y, o.1), i)).collect()
}

fn peer_lines(app: &CityApp) -> Vec<PeerLine> {
    let agora = &app.square.agora;
    agora
        .peers
        .iter()
        .map(|p| PeerLine {
            name: p.name.clone(),
            records: p.records,
            proven: agora.visits.get(&p.log_id).map(|(_, v, _)| v.proven_records()),
            refused: agora.refused.contains(&p.log_id),
        })
        .collect()
}
