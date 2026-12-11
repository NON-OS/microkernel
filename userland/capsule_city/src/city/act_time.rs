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
//! The keys of the time slider: opening a recording to replay, forking the live
//! tape at the moment shown, and moving the playhead of whichever tape is
//! on screen.

use super::app::{new_id, CityApp};
use super::mode::Action;
use super::recordings;

pub fn open(app: &mut CityApp) {
    let Some((names, picked)) = app.hud.recordings.take() else { return };
    let Some(name) = names.get(picked) else { return };
    if let Ok(replay) = recordings::open(name) {
        let mut timeline = super::timeline::Timeline::new();
        timeline.playhead = nonos_city::recorder::Playhead::Held { at: replay.tape.span().0 };
        app.hud.replaying = Some(replay.name.clone());
        app.replay = Some((replay, timeline));
    }
}

pub fn fork(app: &mut CityApp) {
    if app.replay.is_some() {
        return;
    }
    let b = app.live_bounds();
    if let Ok(Some(parent)) = app.timeline.fork(&mut app.log, &mut app.tape, b, new_id()) {
        app.store.forked(parent.bytes());
    }
}

pub fn move_playhead(app: &mut CityApp, action: Action) {
    let (timeline, b) = match &mut app.replay {
        Some((r, tl)) => {
            let (first, end) = r.tape.span();
            (tl, nonos_city::recorder::Bounds { clock: app.now, first, end })
        }
        None => (
            &mut app.timeline,
            nonos_city::recorder::Bounds { clock: app.now, first: app.tape.span().0, end: app.now },
        ),
    };
    let p = &mut timeline.playhead;
    match action {
        Action::Seek(by) => p.seek(by, b),
        Action::PlayPause => p.play_pause(b),
        Action::Speed(up) => p.speed(up, b),
        Action::Live => *p = nonos_city::recorder::Playhead::Live,
        _ => {}
    }
}
