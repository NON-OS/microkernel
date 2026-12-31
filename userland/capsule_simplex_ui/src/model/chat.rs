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

//! One chat as the window holds it.

use alloc::string::String;
use alloc::vec::Vec;

use crate::proto::chat_ref::ChatRef;
use crate::proto::group::Standing;
use crate::proto::item::Item;
use crate::proto::status::Status;

/// The most items a chat keeps. Past it, the window lets go of the end away
/// from what is on screen, and asks the core for that end again when the
/// person scrolls back to it.
pub const KEEP: usize = 1000;
/// More items than one pane ever shows at once: the items above the bottom
/// of the view that are never let go of.
pub const VIEW: usize = 64;

#[derive(Clone, Debug, PartialEq)]
pub struct Chat {
    pub chat: ChatRef,
    pub name: String,
    /// Oldest first.
    pub items: Vec<Item>,
    pub unread: u32,
    /// Its recent items were fetched, not only the last one.
    pub loaded: bool,
    /// How many items are newer than the one at the bottom of the view: 0
    /// while the newest is shown.
    pub below: usize,
    /// The core may hold items older than the first one kept.
    pub older: bool,
    /// Items newer than the last one kept were let go of.
    pub newer: bool,
    /// The item an older page was asked for before, until it comes.
    pub asked: Option<i64>,
    /// The disappearing time set with this contact, in seconds (delete.rs).
    pub timer: Option<u32>,
    /// The person's place in it, for a group (groups.rs).
    pub standing: Standing,
    /// The other members' names, once asked for.
    pub members: Vec<String>,
}

impl Chat {
    pub fn new(chat: ChatRef, name: String) -> Self {
        let (below, older, newer, asked) = (0, true, false, None);
        let timer = None;
        Chat {
            chat,
            name,
            items: Vec::new(),
            unread: 0,
            loaded: false,
            below,
            older,
            newer,
            asked,
            timer,
            standing: Standing::Member,
            members: Vec::new(),
        }
    }

    pub fn last(&self) -> Option<&Item> {
        self.items.last()
    }

    /// What the list says of the chat's last message: its words, or the
    /// file or picture it carries when it has none, after "you: " when the
    /// person wrote it; a line of the chat's own stands as it is.
    pub fn preview(&self) -> String {
        let Some(i) = self.last() else { return String::from("no messages yet") };
        let what = match (&i.file, &i.preview) {
            _ if !i.text.is_empty() => i.text.clone(),
            (Some(f), _) => alloc::format!("file {}", f.name),
            (None, Some(_)) => String::from("picture"),
            (None, None) => String::new(),
        };
        if i.sent && i.said {
            alloc::format!("you: {what}")
        } else {
            what
        }
    }

    /// Takes an item, replacing the one with its id; true when it is new.
    /// The view stays on the items it shows.
    pub fn put(&mut self, item: Item) -> bool {
        if let Some(have) = self.items.iter_mut().find(|i| i.id == item.id) {
            *have = item;
            return false;
        }
        let at = self.items.iter().rposition(|i| i.id < item.id).map_or(0, |p| p + 1);
        if self.below > 0 && at >= self.items.len() - self.below {
            self.below += 1;
        }
        self.items.insert(at, item);
        if self.items.len() > KEEP {
            self.let_go();
        }
        true
    }

    /// One item over KEEP: the oldest goes while it is out of the view's
    /// reach, else the newest, which the core is asked for again later.
    fn let_go(&mut self) {
        let bottom = self.items.len() - 1 - self.below;
        if bottom > VIEW {
            self.items.remove(0);
            self.older = true;
        } else {
            self.items.pop();
            self.newer = true;
            self.below = self.below.saturating_sub(1);
        }
    }

    /// The item with `id` let go of; the view stays on what it shows.
    pub fn remove(&mut self, id: i64) {
        let Some(at) = self.items.iter().position(|i| i.id == id) else { return };
        if self.below > 0 && at >= self.items.len() - self.below {
            self.below -= 1;
        }
        self.items.remove(at);
    }

    pub fn set_status(&mut self, id: i64, status: Status) {
        if let Some(have) = self.items.iter_mut().find(|i| i.id == id) {
            have.status = status;
        }
    }
}
