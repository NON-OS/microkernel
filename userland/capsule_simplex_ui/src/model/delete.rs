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

//! Deleting a message or a chat, and messages that disappear. With the
//! compose line empty, Up and Down pick a message of the open chat; Delete
//! asks first, in the header, and Enter then deletes it: a message the
//! person sent for everyone, or with M here only, one received here only.
//! Delete in the chat list asks to delete the contact and its chat. Ctrl+T
//! steps the open chat's disappearing time; messages sent then disappear
//! that long after they are read. What the core deletes, asked or not,
//! leaves the window too.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use super::state::Model;
use crate::proto::chat_ref::{ChatKind, ChatRef};
use crate::proto::cmd::{Cmd, Everyone};
use crate::proto::item::Item;

/// The disappearing times Ctrl+T steps through, in seconds; None is off.
pub const TIMERS: [Option<u32>; 5] = [None, Some(300), Some(3600), Some(86_400), Some(604_800)];

/// What Delete asked about, waiting for Enter or Esc.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Confirm {
    /// A message of the open chat, by id, and whether the person sent it.
    Item(i64, bool),
    /// A contact and its chat.
    Chat(ChatRef),
    /// The chats kept on this computer (keep.rs).
    Forget,
}

/// A disappearing time in a few words.
pub fn timer_words(ttl: Option<u32>) -> String {
    let Some(s) = ttl else { return String::from("messages stay") };
    let (n, unit) = match s {
        0..3600 => (s / 60, "min"),
        3600..86_400 => (s / 3600, "h"),
        86_400..604_800 => (s / 86_400, "day"),
        _ => (s / 604_800, "week"),
    };
    let plural = if n != 1 && matches!(unit, "day" | "week") { "s" } else { "" };
    format!("messages disappear {n} {unit}{plural} after reading")
}

impl Model {
    /// Up (`older`) or Down with the compose line empty: the message picked
    /// moves; Down past the newest picks none. True when it moved.
    pub fn pick(&mut self, older: bool) -> bool {
        let Some(chat) = self.current() else { return false };
        let ids: Vec<i64> = chat.items.iter().map(|i| i.id).collect();
        let at = self.picked.and_then(|p| ids.iter().position(|&i| i == p));
        let next = match (at, older) {
            (None, true) => ids.len().checked_sub(1),
            (None, false) => return false,
            (Some(0), true) => Some(0),
            (Some(a), true) => Some(a - 1),
            (Some(a), false) if a + 1 < ids.len() => Some(a + 1),
            (Some(_), false) => None,
        };
        let picked = next.map(|n| ids[n]);
        let moved = picked != self.picked;
        self.picked = picked;
        moved
    }

    /// Delete: asks about the picked message, or in the list, the chat.
    pub fn ask_delete(&mut self, in_list: bool) -> bool {
        let Some(chat) = self.current() else { return false };
        let ask = match self.picked.and_then(|p| chat.items.iter().find(|i| i.id == p)) {
            Some(item) if !in_list => Confirm::Item(item.id, item.sent && !item.deleted),
            _ if in_list && chat.chat.kind == ChatKind::Direct => Confirm::Chat(chat.chat),
            _ => return false,
        };
        self.notice = String::from(match ask {
            Confirm::Item(_, true) => {
                "delete this message? Enter for everyone, M here only, Esc keeps it"
            }
            Confirm::Item(_, false) => "delete this message here? Enter deletes, Esc keeps it",
            Confirm::Chat(_) => {
                "delete this contact and the whole chat? Enter deletes, Esc keeps it"
            }
            Confirm::Forget => super::keep::FORGET_ASK,
        });
        self.confirm = Some(ask);
        true
    }

    /// The answer to what Delete asked: Enter (`everyone`), M, or Esc.
    pub(super) fn answer(&mut self, yes: bool, everyone: bool) {
        if self.confirm == Some(Confirm::Forget) {
            self.confirm = None;
            self.notice.clear();
            if yes && everyone {
                self.forget();
            }
            return;
        }
        let (Some(ask), Some(chat)) = (self.confirm.take(), self.selected) else { return };
        self.notice.clear();
        if !yes {
            return;
        }
        match ask {
            Confirm::Item(id, sent) => {
                let all = if sent && everyone { Everyone::Yes } else { Everyone::No };
                self.outbox.push(Cmd::DeleteItem(chat, id, all));
            }
            Confirm::Chat(c) => self.outbox.push(Cmd::DeleteChat(c)),
            Confirm::Forget => {}
        }
    }

    /// Ctrl+T: the open chat's next disappearing time, set with the contact.
    pub fn step_timer(&mut self) -> bool {
        let Some(at) = self.selected.and_then(|c| self.find(c)) else { return false };
        let chat = &mut self.chats[at];
        if chat.chat.kind != ChatKind::Direct {
            self.notice = String::from("disappearing messages are set per contact");
            return true;
        }
        let here = TIMERS.iter().position(|t| *t == chat.timer).unwrap_or(0);
        chat.timer = TIMERS[(here + 1) % TIMERS.len()];
        self.outbox.push(Cmd::Timer(chat.chat.id, chat.timer));
        self.notice = timer_words(chat.timer);
        true
    }

    /// The core deleted items: each goes, or its mark takes its place.
    pub(super) fn deleted(&mut self, items: Vec<(ChatRef, i64, Option<Item>)>) {
        for (chat, id, mark) in items {
            let Some(at) = self.find(chat) else { continue };
            let c = &mut self.chats[at];
            match mark.filter(|m| m.id == id) {
                Some(m) => _ = c.put(m),
                None => c.remove(id),
            }
            if self.picked == Some(id) && c.items.iter().all(|i| i.id != id) {
                self.picked = None;
            }
        }
    }

    /// The core deleted a chat: it leaves the list, and another opens.
    pub(super) fn chat_deleted(&mut self, chat: ChatRef) {
        let Some(at) = self.find(chat) else { return };
        self.chats.remove(at);
        if self.selected == Some(chat) {
            (self.selected, self.picked) = (None, None);
            if !self.chats.is_empty() {
                self.select(0);
            }
        }
    }
}
