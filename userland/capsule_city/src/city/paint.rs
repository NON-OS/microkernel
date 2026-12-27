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
//! Street as the user stretch of the street in the art of the terminal, and
//! the display over it.

use alloc::vec::Vec;
use city_scene::scene::BELOW;
use city_scene::{Owner, Scene};
use nonos_app_skeleton::PaintBuffer;
use nonos_city::recorder::Bounds;
use nonos_city::{City, Stats};
use nonos_toolkit::design::city_theme::CITY_THEMES;

use super::app::CityApp;
use super::fault::Fault;
use super::hud::{self, AgoraView, PeerLine, Slider};
use super::mode::Mode;

pub fn paint(app: &mut CityApp, fb: &mut PaintBuffer) {
    let (w, h, stride, now) = (fb.width, fb.height, fb.stride_words as usize, app.now);
    app.deco = super::deco::advance(app.deco, super::deco::moving(app.still));
    let deco = app.deco;
    let visiting = match app.hud.mode {
        Mode::Spectate => app.square.agora.peers.get(app.square.picked).map(|p| p.log_id),
        _ => None,
    };
    let lines = peer_lines(app);
    let address = app.square.agora.me.map(|a| a.to_hex());
    let draft = app.square.draft.clone();
    let (status, open, picked, panel, page) = (
        app.square.status,
        app.square.agora.open,
        app.square.picked,
        app.square.panel,
        app.square.page,
    );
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
        let scene = app.scene.get_or_insert_with(Scene::new);
        let (owner, size) = (&app.feet.owner, (w as usize, h as usize));
        marks = Some(street(scene, owner, city, (at, deco), fb.pixels, stride, size));
    } else {
        app.looks.before(app.theme, super::deco::moving(app.still), super::budget::room());
        match app.looks.draw(app.look, city, (at, deco), (fb.pixels, stride), (w, h)) {
            Ok(()) => super::look_lines::painted(&mut app.look_said, app.look, (w, h)),
            /* Said once: the City goes on in the Blueprint, which fits. */
            Err(why) if why == super::looks::NO_ROOM => {
                super::look_lines::gave_way(app.look);
                app.hud.faults.raise(now, Fault::Paint(why));
                app.look = super::looks::Look::Blueprint;
            }
            Err(why) => app.hud.faults.raise(now, Fault::Paint(why)),
        }
    }
    // The art direction over the city just drawn, before the roles of the HUD.
    let theme = &CITY_THEMES[app.theme % CITY_THEMES.len()];
    super::frame_slow::mark(super::frame_slow::AFTER_LOOK);
    app.looks.grade.apply(theme, (fb.pixels, stride), (w, h), super::deco::moving(app.still));
    super::frame_slow::mark(super::frame_slow::AFTER_GRADE);
    super::look_lines::theme_painted(&mut app.theme_said, app.theme, theme.key, (w, h));
    let slider = Slider { playhead, bounds, label };
    let view =
        AgoraView { address, status, open, peers: &lines, picked, draft: draft.as_deref(), page };
    let agora = panel.then_some(&view);
    if let Some(marks) = marks {
        hud::paint_tags(fb, city, &marks, app.hud.picked);
    }
    hud::paint(fb, &app.hud, &Stats::of(city), city, &slider, agora, app.now);
    if app.hud.mode == Mode::Street {
        let scene = app.scene.get_or_insert_with(Scene::new);
        hud::paint_map(fb, city, scene, &app.feet.owner, app.hud.picked);
    }
}

/// Street: the scene drawn at the largest whole scale that keeps it at
/// least 240 street pixels tall, centred, its catwalk over the panels at
/// the foot of the screen; and where the marker shows of each agent.
fn street(
    scene: &mut Scene,
    owner: &Owner,
    city: &City,
    (at, deco): (u64, u64),
    px: &mut [u32],
    stride: usize,
    (w, h): (usize, usize),
) -> Vec<(i32, i32, usize)> {
    let k = (h / 240).max(2);
    let (sw, sh) = (w / k, h / k);
    scene.below = BELOW + hud::foot_at(w as u32) as i64 / k as i64;
    scene.render_with(city, (at, deco), owner, sw, sh);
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
