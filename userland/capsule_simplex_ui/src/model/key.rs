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

//! What each key does where the focus is.

use super::focus::{Focus, Key};
use super::state::Model;

impl Model {
    /// Takes one key; true when the window must repaint.
    pub fn on_key(&mut self, key: Key) -> bool {
        let f = self.focus;
        self.joining = false;
        match (key, f) {
            /* The name is asked for alone: no other field takes the keys. */
            (Key::Enter, Focus::Name) => self.focus = Focus::Named,
            (Key::Backspace, Focus::Name) => _ = self.name.pop(),
            (Key::Char(ch), Focus::Name) => self.insert(ch.encode_utf8(&mut [0u8; 4])),
            (_, Focus::Name | Focus::Named) => return false,
            /* What Delete asked is answered before anything else. */
            (Key::Enter, _) if self.confirm.is_some() => self.answer(true, true),
            (Key::Char('m' | 'M'), _) if self.confirm.is_some() => self.answer(true, false),
            (Key::Esc, _) if self.confirm.is_some() => self.answer(false, false),
            (_, _) if self.confirm.is_some() => return false,
            /* A file moving through Files is stopped by Esc first. */
            (Key::Esc, _) if self.transfer.is_some() => return self.cancel_transfer(),
            /* A link shown whole stands over the open chat: no letter goes
             * to a chat the person does not see. */
            (
                Key::Char(_) | Key::Enter | Key::Tab | Key::Backspace | Key::Delete | Key::Timer,
                Focus::List | Focus::Compose,
            ) if self.panel.is_some() => return false,
            (Key::Delete, Focus::List) => return self.ask_delete(true),
            (Key::Delete, Focus::Compose) => return self.ask_delete(false),
            (Key::Timer, _) => return self.step_timer(),
            (Key::Up | Key::Down, Focus::Compose) if self.compose.is_empty() => {
                return self.pick(key == Key::Up);
            }
            /* A link shown whole is closed before anything else Esc does. */
            (Key::Esc, _) if self.panel.is_some() => self.panel = None,
            (Key::Enter, Focus::Link) => self.connect_link(),
            (Key::Backspace, Focus::Link) => _ = self.link.pop(),
            (Key::Esc, Focus::Link) => self.focus = Focus::List,
            (Key::Char(ch), Focus::Link) => self.insert(ch.encode_utf8(&mut [0u8; 4])),
            (Key::Scroll(items), _) => return self.scroll(items),
            (Key::Connect, _) => self.open_connect(),
            (Key::Accept, _) => _ = self.accept_oldest(),
            (Key::Invite, _) => self.invite(),
            (Key::Address, _) => self.show_address(),
            (Key::Search, _) => {
                self.focus = Focus::Search;
                self.search.clear();
            }
            (Key::Up | Key::Down, Focus::List | Focus::Search) => {
                return self.step(if key == Key::Up { -1 } else { 1 });
            }
            /* With no chat open only a command is written: no one reads a message. */
            (Key::Char('/'), Focus::List | Focus::Compose) if self.begins() => {
                self.compose.clear();
                self.focus = Focus::Compose;
                self.insert("/");
            }
            (Key::Char(_), Focus::List | Focus::Compose) if self.begins() => return false,
            (Key::Tab | Key::Enter, Focus::List) if self.begins() => return false,
            (Key::Tab, Focus::Compose) => self.focus = Focus::List,
            (Key::Tab | Key::Enter, _) if f != Focus::Compose => {
                self.focus = Focus::Compose;
                self.search.clear();
            }
            (Key::Enter, _) => return self.submit(),
            (Key::Esc, Focus::List) => return false,
            (Key::Esc, _) => {
                self.focus = Focus::List;
                self.search.clear();
            }
            (Key::Backspace, Focus::Search) => {
                self.search.pop();
            }
            (Key::Backspace, _) => {
                self.compose.pop();
            }
            (Key::Char(ch), _) => {
                if f == Focus::List {
                    self.focus = Focus::Compose;
                }
                let mut buf = [0u8; 4];
                self.insert(ch.encode_utf8(&mut buf));
                if f == Focus::Search {
                    self.follow_search();
                }
            }
            _ => return false,
        }
        if f == Focus::Search && key == Key::Backspace {
            self.follow_search();
        }
        true
    }
}
