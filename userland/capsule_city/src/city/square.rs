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
//! The hand of the user in the Agora: greeting peers, visiting or messaging the
//! picked one, pasting a peer address, opening or closing the city to
//! visitors (a law, so the log keeps it), and writing a message a key at a
//! time.

use alloc::string::String;
use alloc::vec;

use city_agora::Address;
use nonos_app_skeleton::input::text::text_char;
use nonos_app_skeleton::{clipboard_paste, KEY_BACKSPACE, KEY_ENTER, KEY_ESC};
use nonos_eventlog::{Command, CommandOp, Event};

use super::agora::event;
use super::app::CityApp;
use super::mode::Action;

/// The law that says whether others may visit, and its two values.
pub const VISITORS: &str = "visitors";

pub fn open_to_visitors(app: &CityApp) -> bool {
    app.tape.head().hall.laws.get(VISITORS).is_some_and(|v| v == "open")
}

fn picked(app: &CityApp) -> Option<(Address, [u8; 16])> {
    app.square.agora.peers.get(app.square.picked).map(|p| (p.address, p.log_id))
}

/// What an Agora key does; false when the panel is closed and it is not A.
pub fn act(app: &mut CityApp, action: Action) -> bool {
    if action != Action::Agora && !app.square.panel {
        return false;
    }
    let t = app.log_time();
    match action {
        Action::Agora => {
            app.square.panel = !app.square.panel;
            app.square.page = 0;
        }
        // The open panel turns its own pages: the peers, then the address
        // where the window has no room for both (hud/agora.rs).
        Action::Page(_) => app.square.page ^= 1,
        Action::Greet => {
            let log_id =
                nonos_eventlog::LogHeader::decode(app.log.bytes()).map_or([0; 16], |h| h.log_id);
            for send in app.square.agora.hello(log_id, app.log.len()) {
                app.square.send(send);
            }
        }
        Action::Visit => {
            if let Some((to, log_id)) = picked(app) {
                if let Some(send) = app.square.agora.visit(to, log_id) {
                    app.square.send(send);
                }
            }
        }
        Action::Compose => app.square.draft = picked(app).map(|_| String::new()),
        Action::Paste => paste(app, t),
        Action::Gate => {
            let arg = if open_to_visitors(app) { "visitors=closed" } else { "visitors=open" };
            let law = Command { op: CommandOp::Law, agent: 0, task: 0, arg };
            app.write(t, &Event::Command(law));
        }
        _ => return false,
    }
    app.fold();
    true
}

fn paste(app: &mut CityApp, t: u64) {
    let mut buf = vec![0u8; 1024];
    let Ok(n) = clipboard_paste(&mut buf) else {
        app.square.status = "the clipboard could not be read";
        return;
    };
    let Ok(text) = core::str::from_utf8(&buf[..n]) else {
        app.square.status = "the clipboard's text could not be read";
        return;
    };
    match Address::from_hex(text) {
        Some(address) => {
            app.square.agora.meet(address, t);
        }
        None => app.square.status = "the clipboard holds no city address",
    }
}

/// A key while a message is being written: letters add to it, Backspace
/// takes one back, Enter sends it to the picked city, Esc drops it.
pub fn draft_key(app: &mut CityApp, code: u32) {
    let Some(draft) = app.square.draft.as_mut() else { return };
    match code {
        KEY_ESC => app.square.draft = None,
        KEY_BACKSPACE => {
            draft.pop();
        }
        KEY_ENTER => {
            let text = app.square.draft.take().unwrap_or_default();
            let Some((to, _)) = picked(app) else { return };
            match app.square.agora.say(to, &text) {
                Ok((send, note)) => {
                    app.square.send(send);
                    let t = app.log_time();
                    app.write(t, &event(&note));
                }
                Err(e) => app.square.status = e.says(),
            }
        }
        c => {
            if let Some(ch) = text_char(c) {
                draft.push(ch);
            }
        }
    }
}
