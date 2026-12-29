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

//! Groups. On the compose line, `/group <name>` makes one, and in an open
//! group `/add <contact>` invites a contact by name, `/join` takes an
//! invitation, `/leave` leaves and `/members` lists who is in it. What the
//! core says of a group is said in the header and kept as the person's
//! place in it; a group the person is not in takes no message.

use crate::proto::clean::quoted as q;
use alloc::format;
use alloc::string::String;

use super::chat::Chat;
use super::state::Model;
use crate::proto::chat_ref::{ChatKind, ChatRef};
use crate::proto::clean;
use crate::proto::cmd::Cmd;
use crate::proto::group::{GroupEvent, Standing};

/// The longest group name the line takes, in bytes.
pub const GROUP_NAME_MAX: usize = 64;
/// The most member names said in the header; the rest are counted.
pub const NAMES_SAID: usize = 8;

pub const NOT_A_GROUP: &str = "open a group first";
pub const BAD_GROUP_NAME: &str = "a group's name is 1 to 64 bytes of plain text";

/// Why a message cannot go to a group the person is not in, or None.
pub fn closed(standing: Standing) -> Option<&'static str> {
    match standing {
        Standing::Member => None,
        Standing::Invited => Some("you are invited to this group; /join takes it"),
        Standing::Left => Some("you left this group"),
        Standing::Removed => Some("you were removed from this group"),
        Standing::Ended => Some("this group was deleted by its owner"),
    }
}

impl Model {
    fn open_group(&mut self) -> Option<i64> {
        let g = self.selected.filter(|c| c.kind == ChatKind::Group);
        if g.is_none() {
            self.notice = String::from(NOT_A_GROUP);
        }
        g.map(|c| c.id)
    }

    /// `/group <name>`.
    pub(super) fn new_group(&mut self, name: &str) {
        let ok = (1..=GROUP_NAME_MAX).contains(&name.len()) && clean::name(name) == name;
        if !ok {
            self.notice = String::from(BAD_GROUP_NAME);
            return;
        }
        self.outbox.push(Cmd::NewGroup(String::from(name)));
    }

    /// `/add <contact>`: the contact of that name, exactly as listed.
    pub(super) fn add_member(&mut self, name: &str) {
        let Some(g) = self.open_group() else { return };
        let found = self.chats.iter().find(|c| c.chat.kind == ChatKind::Direct && c.name == name);
        match found.map(|c| c.chat.id) {
            Some(contact) => self.outbox.push(Cmd::AddMember(g, contact)),
            None => self.notice = format!("no contact is named {}", clean::name(name)),
        }
    }

    /// `/join`, `/leave` and `/members` in the open group.
    pub(super) fn group_word(&mut self, word: &str) {
        let Some(g) = self.open_group() else { return };
        let standing = self.current().map_or(Standing::Member, |c| c.standing);
        self.outbox.push(match (word, standing) {
            ("/join", Standing::Invited) => Cmd::JoinGroup(g),
            ("/join", _) => {
                self.notice = String::from("there is no invitation to take in this group");
                return;
            }
            ("/leave", Standing::Member | Standing::Invited) => Cmd::LeaveGroup(g),
            ("/leave", s) => {
                self.notice = String::from(closed(s).unwrap_or(""));
                return;
            }
            _ => Cmd::Members(g),
        });
    }

    fn group_chat(&mut self, chat: ChatRef, name: &str) -> &mut Chat {
        let at = self.find(chat).unwrap_or_else(|| {
            self.chats.insert(0, Chat::new(chat, String::from(name)));
            0
        });
        &mut self.chats[at]
    }

    fn set_standing(&mut self, chat: ChatRef, name: &str, standing: Standing) {
        self.group_chat(chat, name).standing = standing;
    }

    /// What the core said of a group.
    pub(super) fn group_event(&mut self, e: GroupEvent) {
        self.notice = match e {
            GroupEvent::Created(chat, name) => {
                self.set_standing(chat, &name, Standing::Member);
                let at = self.find(chat).unwrap_or(0);
                self.select(at);
                format!("made the group {}; /add <contact> invites someone", q(&name))
            }
            GroupEvent::Invited { chat, group, by } => {
                self.set_standing(chat, &group, Standing::Invited);
                format!("{} invites you to {}; open it and type /join", q(&by), q(&group))
            }
            GroupEvent::SentInvite { group, contact } => {
                format!("invited {} to {}", q(&contact), q(&group))
            }
            GroupEvent::Joining(chat, name) => {
                self.set_standing(chat, &name, Standing::Member);
                format!("joining {}", q(&name))
            }
            GroupEvent::Joined { chat, group, member } => {
                self.set_standing(chat, &group, Standing::Member);
                match member.is_empty() {
                    true => format!("you joined {}", q(&group)),
                    false => format!("{} joined {}", q(&member), q(&group)),
                }
            }
            GroupEvent::Left { chat, group, member: None } => {
                self.set_standing(chat, &group, Standing::Left);
                format!("you left {}", q(&group))
            }
            GroupEvent::Left { group, member: Some(m), .. } => {
                format!("{} left {}", q(&m), q(&group))
            }
            GroupEvent::Removed { chat, group, member: None } => {
                self.set_standing(chat, &group, Standing::Removed);
                format!("you were removed from {}", q(&group))
            }
            GroupEvent::Removed { group, member: Some(m), .. } => {
                format!("{} was removed from {}", q(&m), q(&group))
            }
            GroupEvent::Ended(chat, name) => {
                self.set_standing(chat, &name, Standing::Ended);
                format!("{} was deleted by its owner", q(&name))
            }
            GroupEvent::Members(chat, names) => {
                let said = names
                    .iter()
                    .take(NAMES_SAID)
                    .map(|n| q(n))
                    .collect::<alloc::vec::Vec<_>>()
                    .join(", ");
                let more = names.len().saturating_sub(NAMES_SAID);
                let n = names.len();
                if let Some(at) = self.find(chat) {
                    self.chats[at].members = names;
                }
                match (n, more) {
                    (0, _) => String::from("no one else is in this group yet"),
                    (_, 0) => format!("{n} in the group besides you: {said}"),
                    _ => format!("{n} in the group besides you: {said} and {more} more"),
                }
            }
        };
    }
}
