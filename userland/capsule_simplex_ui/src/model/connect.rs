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
//! SimpleX link; anything else is refused there, in words. Once the contact
//! connects, their chat opens when it is what the person waits for.

use alloc::string::String;

use super::focus::Focus;
use super::panel::PanelKind;
use super::says::{CONNECTING, NOT_A_LINK};
use super::state::Model;
use crate::proto::chat_ref::ChatRef;
use crate::proto::clean;
use crate::proto::cmd::Cmd;

/// How a SimpleX link begins: the web form of a relay, or the app scheme.
const SCHEMES: [&str; 2] = ["https://", "simplex:/"];

/// `text` as a link to hand the core, or None when it is not one: its ends
/// trimmed and its scheme in small letters, as a phone that capitalises the
/// first letter of a field leaves it (the core refuses `Https://`).
pub fn simplex_link(text: &str) -> Option<String> {
    let link = clean::link(text.trim())?;
    let scheme = SCHEMES.iter().find(|s| {
        link.len() > s.len() && link.as_bytes()[..s.len()].eq_ignore_ascii_case(s.as_bytes())
    })?;
    Some([scheme, &link[scheme.len()..]].concat())
}

/// Text pasted into the link field: its lines, each trimmed, joined into
/// one, as a link copied from where it was wrapped arrives in pieces.
pub fn joined(text: &str) -> String {
    text.lines().map(str::trim).collect()
}

impl Model {
    /// Ctrl+L: the field for a link, empty.
    pub fn open_connect(&mut self) {
        self.panel = None;
        self.link.clear();
        self.focus = Focus::Link;
    }

    /// Whether a paste takes every line of the clipboard: the link field
    /// does, joining them (joined); every other field takes the first.
    pub fn takes_lines(&self) -> bool {
        self.focus == Focus::Link
    }

    /// Enter in the field: the link to the core, or why it is not one.
    pub(super) fn connect_link(&mut self) {
        match simplex_link(&self.link) {
            Some(link) => {
                self.outbox.push(Cmd::Connect(link));
                self.link.clear();
                self.joining = true;
                self.focus = Focus::List;
                self.notice = String::from(CONNECTING);
            }
            None => self.notice = String::from(NOT_A_LINK),
        }
    }

    /// `chat` connected. Its chat opens for the first message when none is
    /// open, when the one-time link is still shown (it is used now, and it
    /// stood over the open chat), or when a link was given and nothing was
    /// pressed since. With words on the line, or another field open, the
    /// chat they are for stays.
    pub(super) fn open_joined(&mut self, chat: ChatRef) {
        let shown = self.panel.as_ref().is_some_and(|p| p.kind == PanelKind::Invitation);
        if shown {
            self.panel = None;
        }
        let waited = core::mem::take(&mut self.joining) || shown;
        let idle = self.compose.is_empty()
            && self.confirm.is_none()
            && matches!(self.focus, Focus::List | Focus::Compose);
        if self.selected.is_none() || (waited && idle) {
            self.selected = Some(chat);
            self.picked = None;
            self.open_selected();
        }
    }
}
