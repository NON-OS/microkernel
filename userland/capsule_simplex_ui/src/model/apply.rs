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

//! What an answer or an event from the core does to the model.

use alloc::format;
use alloc::string::String;

use super::chat::Chat;
use super::focus::Conn;
use super::lost::LOST;
use super::panel::{Panel, PanelKind};
use super::route::{no_route, NO_ROUTE};
use super::says::{no_room, refused, CONNECTING, INVITATION, NO_ADDRESS, NO_ROOM};
use super::state::Model;
use crate::proto::envelope::Incoming;
use crate::proto::resp::Resp;

impl Model {
    /// Applies one frame; true when the window must repaint.
    pub fn apply(&mut self, msg: Incoming) -> bool {
        match msg.resp {
            Resp::Chats(list) => {
                if self.conn != Conn::Ready {
                    self.say_step(super::dev_line::Step::CoreReady);
                }
                self.conn = Conn::Ready;
                if self.notice == LOST || self.notice == super::lost::HELD {
                    self.notice.clear();
                }
                for data in list {
                    self.take_chat(data, false);
                }
                self.drop_gone();
                if self.selected.is_none() {
                    self.selected = self.chats.first().map(|c| c.chat);
                    self.open_selected();
                }
            }
            Resp::Chat(data) => {
                let opened = Some(data.chat) == self.selected;
                self.take_chat(data, true);
                if opened {
                    self.mark_read();
                }
            }
            Resp::NewItems(items) => {
                self.routed();
                self.new_items(items)
            }
            Resp::Status(items) => {
                self.routed();
                self.statuses(items)
            }
            Resp::Request { id, name } => {
                self.notice = super::asking::words(&name);
                self.requests.push((id, name));
            }
            Resp::Connected { chat, name } => {
                self.routed();
                self.notice = format!("{} is connected", crate::proto::clean::quoted(&name));
                self.say_step(super::dev_line::Step::Joined);
                if self.find(chat).is_none() {
                    self.chats.insert(0, Chat::new(chat, name));
                }
                // With no chat open the pane takes no letter, so the first
                // contact's chat opens for the first message to them.
                if self.selected.is_none() {
                    self.selected = Some(chat);
                    self.open_selected();
                }
            }
            Resp::Address(link) => self.take_address(link),
            Resp::Invitation(link) => {
                self.routed();
                self.notice = String::from(INVITATION);
                self.serial.extend(super::dev_line::invitation_line(&link));
                self.panel = Some(Panel { kind: PanelKind::Invitation, link });
            }
            Resp::Deleted(items, by_peer) => {
                self.routed();
                if by_peer && !items.is_empty() {
                    self.say_step(super::dev_line::Step::DeletedByContact);
                }
                self.deleted(items);
            }
            Resp::GroupDeleted(chat, ids) => {
                self.deleted(ids.into_iter().map(|id| (chat, id, None)).collect());
            }
            Resp::ChatDeleted(chat) => self.chat_deleted(chat),
            Resp::LeftBy { name, .. } => {
                self.notice = format!(
                    "{} deleted the contact; the chat stays here",
                    crate::proto::clean::quoted(&name)
                );
            }
            Resp::Group(e) => self.group_event(e),
            Resp::Updated(items) => self.files_moved(items),
            Resp::ServerTest { passed, why } => self.server_tested(passed, &why),
            Resp::Ok if self.server_set() => {}
            Resp::Error(e) if self.server_refused(&e) => {}
            Resp::Connecting => {
                self.routed();
                self.notice = String::from(CONNECTING);
            }
            Resp::NotConnected { group } => {
                self.notice = String::from(if group {
                    super::says::GROUP_SHUT
                } else {
                    super::says::HAVE_THEM
                });
            }
            Resp::Error(e) if self.notice == CONNECTING && e.ends_with("AUTH") => {
                self.notice = String::from(super::says::USED_LINK);
            }
            Resp::Error(e) if no_route(&e) => {
                self.route_down = true;
                self.notice = String::from(NO_ROUTE);
            }
            Resp::Error(e) if e.ends_with("userContactLinkNotFound") => {
                self.notice = String::from(NO_ADDRESS);
            }
            Resp::Error(e) if e.ends_with("invalidConnReq") => {
                self.notice = String::from(super::says::BAD_LINK);
            }
            Resp::Error(e) if no_room(&e) => self.notice = String::from(NO_ROOM),
            Resp::Error(e) => self.notice = refused(&e),
            Resp::Ok | Resp::Other(_) => return false,
        }
        true
    }
}
