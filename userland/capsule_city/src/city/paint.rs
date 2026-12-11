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
//! Street from where the owner stands, and the display over it.

use nonos_app_skeleton::PaintBuffer;
use nonos_city::recorder::Bounds;
use nonos_city::street::{render_street, tags};
use nonos_city::{Frame, Stats};

use alloc::vec::Vec;

use super::app::CityApp;
use super::hud::{self, AgoraView, PeerLine, Slider};
use super::mode::Mode;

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
    let peer_city = visiting.and_then(|id| visited.city(agora, id));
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
    let mut street = None;
    if let Some(mut frame) = Frame::new(fb.pixels, stride, w, h) {
        if app.hud.mode == Mode::Street {
            app.depth.resize((w * h) as usize, 0);
            let cam = render_street(city, at, &app.feet.walker, &mut frame, &mut app.depth);
            street = Some(tags(city, &cam, at, &app.depth, w as i32));
        } else {
            app.renderer.render(city, at, &mut frame);
        }
    }
    let slider = Slider { playhead, bounds, label };
    let view = AgoraView { address, status, open, peers: &lines, picked, draft: draft.as_deref() };
    let agora = panel.then_some(&view);
    if let Some(tags) = street {
        hud::paint_tags(fb, city, &tags, app.hud.picked);
    }
    hud::paint(fb, &app.hud, &Stats::of(city), city, &slider, agora);
    if app.hud.mode == Mode::Street {
        hud::paint_radar(fb, city, &app.feet.walker, at, app.hud.picked);
    }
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
