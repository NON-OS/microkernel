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

//! The whole of what the window shows, and the commands it has yet to send.

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use super::chat::Chat;
use super::focus::{Conn, Focus};
use crate::proto::chat_ref::ChatRef;
use crate::proto::cmd::Cmd;

#[derive(Debug)]
pub struct Model {
    /// Most recent first.
    pub chats: Vec<Chat>,
    pub selected: Option<ChatRef>,
    pub focus: Focus,
    pub compose: String,
    pub search: String,
    /// A link pasted to connect through (connect.rs).
    pub link: String,
    /// The name asked for when the core has no profile yet (start.rs).
    pub name: String,
    pub conn: Conn,
    /// The channel was lost: the first message waiting is looked for in
    /// its chat before it is sent again (lost.rs).
    pub resent: bool,
    /// Our address, once the core said it.
    pub address: Option<String>,
    /// The link shown whole, as a QR code and its text (panel.rs).
    pub panel: Option<super::panel::Panel>,
    /// A link was handed to the core and nothing was pressed since: the one
    /// who connects through it is whom the person waits for (connect.rs).
    pub joining: bool,
    /// The core could not reach a relay, and nothing has crossed one since.
    pub route_down: bool,
    /// The box's word for where the chats are held, once it says (home.rs).
    pub home: String,
    /// When the box was last asked where the kept chats stand (keep.rs).
    pub keep_looked: i64,
    /// Since when the core is up and the chats have not come (says.rs).
    pub link_waited: Option<i64>,
    /// That wait has gone on past LINK_LONG_MS.
    pub link_long: bool,
    /// The message Up and Down picked in the open chat (delete.rs).
    pub picked: Option<i64>,
    /// What Delete asked, waiting for its answer.
    pub confirm: Option<super::delete::Confirm>,
    /// The person asked for the address and the core has not said it yet.
    pub address_asked: bool,
    /// Lines for the serial log, taken by the pump (dev_line.rs).
    pub serial: Vec<String>,
    /// Calls on the core's box, taken by the pump (box_ask.rs).
    pub box_out: Vec<super::box_ask::BoxAsk>,
    /// Calls on Files for one file, taken by the pump (pick_ask.rs).
    pub pick_out: Vec<super::pick_ask::PickAsk>,
    /// A file being attached or saved through Files (transfer.rs).
    pub transfer: Option<super::transfer::Transfer>,
    /// A message came in a chat that is not open, not yet noticed (notify.rs).
    pub unseen: bool,
    /// When the last notice was raised.
    pub noticed_at: Option<i64>,
    /// The window holds the keyboard, by the window manager's word; a
    /// message in the open chat then needs no notice (notify.rs).
    pub in_front: bool,
    /// The person's own server while the core tests or sets it (servers.rs).
    pub server: Option<super::servers::Server>,
    /// Contact requests not yet accepted, by id and name.
    pub requests: Vec<(i64, String)>,
    /// One line for the last thing the core said that is not a chat item.
    pub notice: String,
    /// Commands for the transport, oldest first: the network the core uses
    /// goes before anything else is asked of it.
    pub outbox: Vec<Cmd>,
}

impl Model {
    pub fn new() -> Self {
        Model {
            chats: Vec::new(),
            selected: None,
            focus: Focus::List,
            compose: String::new(),
            search: String::new(),
            name: String::new(),
            link: String::new(),
            conn: Conn::Offline,
            resent: false,
            address: None,
            panel: None,
            joining: false,
            address_asked: false,
            serial: Vec::new(),
            box_out: vec![super::box_ask::BoxAsk::Keep(nonos_serve_wire::boxed::KEEP_STATE)],
            pick_out: Vec::new(),
            transfer: None,
            unseen: false,
            noticed_at: None,
            in_front: true,
            server: None,
            route_down: false,
            home: String::new(),
            keep_looked: 0,
            link_waited: None,
            link_long: false,
            picked: None,
            confirm: None,
            requests: Vec::new(),
            notice: String::new(),
            outbox: vec![Cmd::Network, Cmd::FilesFolder, Cmd::Chats, Cmd::ShowAddress],
        }
    }
}

impl Default for Model {
    fn default() -> Self {
        Model::new()
    }
}
