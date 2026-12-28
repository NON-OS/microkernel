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

//! Connecting through someone else's link: Ctrl+L opens a field the link is
//! pasted or typed into, and Enter hands it to the core once it reads as a
//! SimpleX link; anything else is refused there, in words.

use alloc::string::String;

use super::focus::Focus;
use super::says::{CONNECTING, NOT_A_LINK};
use super::state::Model;
use crate::proto::clean;
use crate::proto::cmd::Cmd;

/// How a SimpleX link begins: the web form of a relay, or the app scheme.
const SCHEMES: [&str; 2] = ["https://", "simplex:/"];

/// `text` as a link to hand the core, or None when it is not one.
pub fn simplex_link(text: &str) -> Option<String> {
    let link = clean::link(text.trim())?;
    SCHEMES.iter().any(|s| link.starts_with(s) && link.len() > s.len()).then_some(link)
}

impl Model {
    /// Ctrl+L: the field for a link, empty.
    pub fn open_connect(&mut self) {
        self.panel = None;
        self.link.clear();
        self.focus = Focus::Link;
    }

    /// Enter in the field: the link to the core, or why it is not one.
    pub(super) fn connect_link(&mut self) {
        match simplex_link(&self.link) {
            Some(link) => {
                self.outbox.push(Cmd::Connect(link));
                self.link.clear();
                self.focus = Focus::List;
                self.notice = String::from(CONNECTING);
            }
            None => self.notice = String::from(NOT_A_LINK),
        }
    }
}
