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

//! The compose line: text for the open chat, or one of the few commands a
//! person types, since the window has no menus.

use alloc::format;
use alloc::string::String;

use super::command::command;
use super::focus::Focus;
use super::says::NO_REQUEST;
use super::state::Model;
use crate::proto::cmd::Cmd;

/// The longest message the line takes, in bytes. The core's own limit is
/// larger; this keeps one line on screen reasonable.
pub const MAX_COMPOSE: usize = 4096;

/// What follows `word` on a line that is `word` alone or `word` and more.
fn argument<'a>(line: &'a str, word: &str) -> Option<&'a str> {
    let rest = line.strip_prefix(word)?;
    (rest.is_empty() || rest.starts_with(' ')).then(|| rest.trim())
}

impl Model {
    /// Sends the compose line, or runs it when it is a command; true when it
    /// went somewhere.
    pub fn submit(&mut self) -> bool {
        let line = String::from(self.compose.trim());
        if line.is_empty() {
            return false;
        }
        if line == "/accept" {
            if !self.accept_oldest() {
                return false;
            }
        } else if let Some(link) = argument(&line, "/connect").filter(|l| !l.is_empty()) {
            // The same reading as a link pasted with Ctrl+L, and the same
            // words when it is not one; the line stays where it was typed.
            let focus = self.focus;
            self.link = String::from(link);
            self.connect_link();
            self.focus = focus;
        } else if let Some(Cmd::TestServer(address)) = command(&line) {
            self.ask_server(&address);
        } else if let Some(name) = argument(&line, "/group") {
            self.new_group(name);
        } else if let Some(name) = argument(&line, "/add") {
            self.add_member(name);
        } else if matches!(line.as_str(), "/join" | "/leave" | "/members") {
            self.group_word(&line);
        } else if let Some(name) = argument(&line, "/file") {
            self.send_file(name);
        } else if line == "/attach" {
            self.attach();
        } else if line == "/saveas" {
            self.save_as();
        } else if line == "/cancel" {
            if !self.cancel_transfer() {
                self.notice = alloc::string::String::from("no file is moving");
            }
        } else if line == "/keep" {
            self.keep_on();
        } else if line == "/room" {
            self.ask_room();
        } else if line == "/forget" {
            self.ask_forget();
        } else if line == "/save" {
            self.save_file();
        } else if let Some(cmd) = command(&line) {
            self.outbox.push(cmd);
        } else {
            let Some(chat) = self.selected else { return false };
            let standing = self.current().map(|c| c.standing);
            if let Some(why) = standing.and_then(super::groups::closed) {
                self.notice = String::from(why);
                return false;
            }
            let timer = self.current().and_then(|c| c.timer);
            self.outbox.push(match timer {
                Some(s) => Cmd::SendTimed(chat, line, s),
                None => Cmd::Send(chat, line),
            });
            if self.conn != super::focus::Conn::Ready {
                self.notice = String::from(super::lost::HELD);
            }
            self.show_newest();
        }
        self.compose.clear();
        true
    }

    /// Ctrl+A, or `/accept`: the oldest contact request taken; false when no
    /// one has asked, which the notice then says, and false when the notice
    /// in sight is not that request's, drawn whole: it is shown instead, so
    /// a yes is only ever given with the asker named on the screen.
    pub fn accept_oldest(&mut self) -> bool {
        let Some((_, name)) = self.requests.first() else {
            self.notice = String::from(NO_REQUEST);
            return false;
        };
        let asks = super::asking::words(name);
        if self.notice != asks || !super::asking::whole() {
            self.notice = asks;
            return false;
        }
        let (id, name) = self.requests.remove(0);
        self.outbox.push(Cmd::Accept(id));
        self.notice = format!("accepting {}", crate::proto::clean::quoted(&name));
        true
    }

    /// Adds text to the field that has the keys, within its limit.
    pub fn insert(&mut self, text: &str) {
        let (field, max) = match self.focus {
            Focus::Search => (&mut self.search, MAX_COMPOSE),
            Focus::Name => (&mut self.name, super::start_name::NAME_MAX),
            Focus::Link => (&mut self.link, crate::proto::clean::LINK_MAX),
            _ => (&mut self.compose, MAX_COMPOSE),
        };
        for ch in text.chars().filter(|c| !c.is_control()) {
            if field.len() + ch.len_utf8() > max {
                break;
            }
            field.push(ch);
        }
    }
}
