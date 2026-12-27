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
//! What each key does to the window: modes, the legend, the recordings list, the time slider of
//! whichever tape is shown, forks of the live one, the user hand in Command, and stillness.

use nonos_app_skeleton::EventOutcome;
use nonos_toolkit::design::city_theme::CITY_THEMES;

use super::app::CityApp;
use super::fault::Fault;
use super::mode::{on_key as action_of, Action};
use super::recordings;

pub fn on_key(app: &mut CityApp, code: u32) -> EventOutcome {
    if app.square.draft.is_some() {
        super::square::draft_key(app, code);
        return EventOutcome::Repaint;
    }
    let action = action_of(app.hud.mode, code);
    let street = app.hud.mode == super::mode::Mode::Street;
    if super::square::act(app, action) {
        return EventOutcome::Repaint;
    }
    match action {
        Action::Nothing => return EventOutcome::Idle,
        Action::Close => return close(app),
        Action::Switch(mode) => {
            app.feet.release();
            app.hud.mode = mode;
            app.hud.page = 0;
        }
        // The proofs and the receipt turn their own sheets while they are open.
        Action::Page(by) if app.hud.proofs || app.hud.receipt.is_some() => {
            app.hud.sheet = app.hud.sheet.wrapping_add(by)
        }
        Action::Page(by) => app.hud.page = app.hud.page.wrapping_add(by),
        Action::NextAgent => {
            let n = app.scene().figures.len();
            if n > 0 {
                app.hud.picked = (app.hud.picked + 1) % n;
                let picked = app.hud.picked;
                let f = app.scene().figures[picked];
                app.feet.beside(&f);
            }
        }
        Action::Legend => {
            app.hud.legend = !app.hud.legend;
            app.hud.page = 0;
        }
        Action::Still => app.still = !app.still,
        Action::Look => {
            app.look = app.look.next();
            app.hud.look = app.look.name();
        }
        Action::Theme => app.theme = (app.theme + 1) % CITY_THEMES.len(),
        Action::Zoom(closer) => app.looks.zoom(closer),
        Action::Receipt => {
            app.hud.receipt = app.hud.receipt.xor(Some(0));
            app.hud.sheet = 0;
        }
        Action::Proofs => {
            app.hud.proofs = !app.hud.proofs;
            app.hud.sheet = 0;
        }
        Action::Recordings => {
            app.hud.recordings = match app.hud.recordings {
                Some(_) => None,
                None => {
                    let listed =
                        app.hud.faults.note(app.now, recordings::list(), Fault::Recordings);
                    if let Some(names) = &listed {
                        super::recorder_lines::listed(names);
                    }
                    listed.map(|n| (n, 0))
                }
            };
        }
        Action::Pick(by) => pick(app, by),
        Action::Open => super::act_time::open(app),
        Action::Toggle if street && !app.hud.near => return EventOutcome::Idle,
        Action::Approve(_) if street && !app.hud.at_hall => return EventOutcome::Idle,
        Action::Toggle => super::command::toggle(app),
        Action::Approve(yes) => super::command::decide(app, yes),
        Action::Fork => super::act_time::fork(app),
        Action::Seek(_) | Action::PlayPause | Action::Speed(_) | Action::Live => {
            super::act_time::move_playhead(app, action)
        }
        _ => return EventOutcome::Idle,
    }
    EventOutcome::Repaint
}

/// Esc steps back one layer: the list, then the replay, then off the
/// street, then the window.
fn close(app: &mut CityApp) -> EventOutcome {
    if app.hud.receipt.take().is_some() {
        return EventOutcome::Repaint;
    }
    if core::mem::take(&mut app.hud.proofs) {
        return EventOutcome::Repaint;
    }
    if app.hud.recordings.take().is_some() {
        return EventOutcome::Repaint;
    }
    if app.replay.take().is_some() {
        app.hud.replaying = None;
        return EventOutcome::Repaint;
    }
    if app.hud.mode == super::mode::Mode::Street {
        app.feet.release();
        app.hud.mode = super::mode::Mode::Watch;
        return EventOutcome::Repaint;
    }
    EventOutcome::Close
}

fn pick(app: &mut CityApp, by: i32) {
    if app.square.panel {
        let last = app.square.agora.peers.len().saturating_sub(1) as i64;
        app.square.picked = (app.square.picked as i64 + by as i64).clamp(0, last) as usize;
    } else if let Some(picked) = &mut app.hud.receipt {
        let last = app.tape.head().receipts.len().saturating_sub(1) as i64;
        *picked = (*picked as i64 + by as i64).clamp(0, last) as usize;
    } else if let Some((names, picked)) = &mut app.hud.recordings {
        *picked =
            (*picked as i64 + by as i64).clamp(0, names.len().saturating_sub(1) as i64) as usize;
    } else if app.hud.mode == super::mode::Mode::Command {
        app.hud.pick(by, app.tape.head().agents.len());
    }
}
