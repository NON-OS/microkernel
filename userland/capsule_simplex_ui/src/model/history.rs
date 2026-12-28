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

//! Reading back through a chat: the view moves over the items kept, and
//! nearing the oldest it asks the core for the page before it, one page at
//! a time; back at the newest it asks for what was let go of there.

use super::chat::VIEW;
use super::state::Model;
use crate::proto::cmd::{Cmd, PAGE};

/// The items Page Up and Page Down move the view.
pub const PAGE_STEP: usize = 8;

impl Model {
    /// Moves the open chat's view `items` toward the oldest (negative: the
    /// newest); true when it moved.
    pub fn scroll(&mut self, items: i32) -> bool {
        let Some(at) = self.selected.and_then(|c| self.find(c)) else { return false };
        let chat = &mut self.chats[at];
        let most = chat.items.len().saturating_sub(1);
        let step = items.unsigned_abs() as usize;
        let next = if items > 0 {
            chat.below.saturating_add(step)
        } else {
            chat.below.saturating_sub(step)
        };
        let moved = next.min(most) != chat.below;
        chat.below = next.min(most);
        self.reach(at);
        moved
    }

    /// The open chat's view back on its newest item, as when a message goes.
    pub(super) fn show_newest(&mut self) {
        if let Some(at) = self.selected.and_then(|c| self.find(c)) {
            self.chats[at].below = 0;
            self.reach(at);
        }
    }

    /// What the view of chat `at` needs from the core: the newest items
    /// again once it is back at the bottom, or the page before the first item
    /// once the view nears it.
    fn reach(&mut self, at: usize) {
        let chat = &mut self.chats[at];
        if !chat.loaded {
            return;
        }
        if chat.below == 0 && chat.newer {
            chat.newer = false;
            self.outbox.push(Cmd::Chat(chat.chat));
        }
        let near_top = chat.below + VIEW >= chat.items.len();
        if near_top && chat.older && chat.asked.is_none() {
            if let Some(first) = chat.items.first() {
                chat.asked = Some(first.id);
                self.outbox.push(Cmd::Older(chat.chat, first.id));
            }
        }
    }

    /// A page the core sent for chat `at`, `listed` items long. A page
    /// shorter than asked for reaches the start of the chat; an older page as
    /// long as asked for leaves more before it.
    pub(super) fn took_page(&mut self, at: usize, listed: usize) {
        let chat = &mut self.chats[at];
        let full = listed >= PAGE as usize;
        if chat.asked.take().is_some() {
            chat.older = full;
        } else if !full {
            chat.older = false;
        }
    }
}
