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
//! What each key does to the window: modes, the legend, the recordings
//! list, the time slider of whichever tape is shown, forks of the live
//! one, and the hand of the owner in Command.

use nonos_app_skeleton::EventOutcome;

use super::app::{new_id, CityApp};
use super::mode::{on_key as action_of, Action};
use super::recordings;

pub fn on_key(app: &mut CityApp, code: u32) -> EventOutcome {
    if app.square.draft.is_some() {
        super::square::draft_key(app, code);
        return EventOutcome::Repaint;
    }
    let action = action_of(app.hud.mode, code);
    if super::square::act(app, action) {
        return EventOutcome::Repaint;
    }
    match action {
        Action::Nothing => return EventOutcome::Idle,
        Action::Close => return close(app),
        Action::Switch(mode) => app.hud.mode = mode,
        Action::Legend => app.hud.legend = !app.hud.legend,
        Action::Recordings => {
            app.hud.recordings = match app.hud.recordings {
                Some(_) => None,
                None => Some((recordings::list(), 0)),
            };
        }
        Action::Pick(by) => pick(app, by),
        Action::Open => open(app),
        Action::Toggle => super::command::toggle(app),
        Action::Approve(yes) => super::command::decide(app, yes),
        Action::Fork => fork(app),
        Action::Seek(_) | Action::PlayPause | Action::Speed(_) | Action::Live => {
            move_playhead(app, action)
        }
        _ => return EventOutcome::Idle,
    }
    EventOutcome::Repaint
}

/// Esc steps back one layer: the list, then the replay, then the window.
fn close(app: &mut CityApp) -> EventOutcome {
    if app.hud.recordings.take().is_some() {
        return EventOutcome::Repaint;
    }
    if app.replay.take().is_some() {
        app.hud.replaying = None;
        return EventOutcome::Repaint;
    }
    EventOutcome::Close
}

fn pick(app: &mut CityApp, by: i32) {
    if app.square.panel {
        let last = app.square.agora.peers.len().saturating_sub(1) as i64;
        app.square.picked = (app.square.picked as i64 + by as i64).clamp(0, last) as usize;
    } else if let Some((names, picked)) = &mut app.hud.recordings {
        *picked =
            (*picked as i64 + by as i64).clamp(0, names.len().saturating_sub(1) as i64) as usize;
    } else if app.hud.mode == super::mode::Mode::Command {
        app.hud.pick(by, app.tape.head().agents.len());
    }
}

fn open(app: &mut CityApp) {
    let Some((names, picked)) = app.hud.recordings.take() else { return };
    let Some(name) = names.get(picked) else { return };
    if let Ok(replay) = recordings::open(name) {
        let mut timeline = super::timeline::Timeline::new();
        timeline.playhead = nonos_city::recorder::Playhead::Held { at: replay.tape.span().0 };
        app.hud.replaying = Some(replay.name.clone());
        app.replay = Some((replay, timeline));
    }
}

fn fork(app: &mut CityApp) {
    if app.replay.is_some() {
        return;
    }
    let b = app.live_bounds();
    if let Ok(Some(parent)) = app.timeline.fork(&mut app.log, &mut app.tape, b, new_id()) {
        app.store.forked(parent.bytes());
    }
}

fn move_playhead(app: &mut CityApp, action: Action) {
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
