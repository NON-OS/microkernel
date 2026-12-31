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

//! The commands this window sends, in the chat API's own syntax.

use alloc::format;
use alloc::string::String;

use super::chat_ref::ChatRef;
use super::json::push_quoted;
use crate::model::box_file::FOLDER;

/// The core's first user; the window shows one profile.
pub const USER_ID: u32 = 1;
/// How many items opening a chat, or reaching back for older ones, asks for.
pub const PAGE: u32 = 50;

/*
 * The core reaches its relays through the SOCKS endpoint every guest has at
 * 127.0.0.1:9050, which carries a stream over Tor by name.
 * socks=on alone would choose a relay's Tor .onion host, which no Tor
 * exit can reach; host-mode=public keeps the public name, and a preset
 * relay named without a port is then dialled on 443, which every exit drawn
 * for the web takes, not on 5223. timeout=15 is the TCP timeout the core
 * itself uses with a SOCKS proxy; the core started without one uses 7.
 */
/// The network the core is told to use before anything else is asked.
pub const NETWORK: &str = "/network socks=on host-mode=public timeout=15";

/// Whether a deletion reaches the other side too.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Everyone {
    Yes,
    No,
}

fn send(c: &ChatRef, ttl: &str, text: &str) -> String {
    let mut body = String::new();
    push_quoted(&mut body, text);
    format!(
        "/_send {}{ttl} json [{{\"msgContent\":{{\"type\":\"text\",\"text\":{body}}}}}]",
        c.text()
    )
}

#[derive(Clone, Debug, PartialEq)]
pub enum Cmd {
    /// `/network socks=on ...`: reach relays through the SOCKS endpoint.
    Network,
    /// `/_get chats 1 pcc=on`: every chat with its last item.
    Chats,
    /// `/_get chat @<id> count=50`.
    Chat(ChatRef),
    /// `/_get chat @<id> before=<item> count=50`: the page older than an item.
    Older(ChatRef, i64),
    /// `/_send @<id> json [...]`: one text message.
    Send(ChatRef, String),
    /// `/_send @<id> ttl=<s> json [...]`: one text message that disappears
    /// `s` seconds after it is read.
    SendTimed(ChatRef, String, u32),
    /// `/_delete item @<id> <item> broadcast|internal`: one message deleted
    /// for everyone, or here only.
    DeleteItem(ChatRef, i64, Everyone),
    /// `/_delete @<id> full`: the contact and its chat deleted; the other
    /// side is told.
    DeleteChat(ChatRef),
    /// `/_set prefs @<id> {...}`: disappearing messages on, after `s`
    /// seconds, or off.
    Timer(i64, Option<u32>),
    /// `/_read chat @<id>`: mark the chat read.
    Read(ChatRef),
    /// `/connect <link>`: connect through someone's link, long or short. The
    /// core's `/_connect 1 <link>` reads the long form alone, and every link
    /// it makes is given out in its short one.
    Connect(String),
    /// `/_connect 1`: make a one-time invitation link.
    Invite,
    /// `/_group 1 {"displayName":...}`: make a group with this name.
    NewGroup(String),
    /// `/_add #<group> <contact> member`: invite a contact as a member.
    AddMember(i64, i64),
    /// `/_join #<group>`: take an invitation.
    JoinGroup(i64),
    /// `/_leave #<group>`.
    LeaveGroup(i64),
    /// `/_members #<group>`: who is in it.
    Members(i64),
    /// `/_files_folder /root/files`: where the core keeps files, in its box.
    FilesFolder,
    /// `/_send <ref> json [{fileSource,...}]`: a file already in the files
    /// folder, by its name there.
    SendFile(ChatRef, String),
    /// `/freceive <file> <path>`: take an offered file into the files folder.
    ReceiveFile(i64, String),
    /// `/smp test <server>`: the core tries the server before it is used.
    TestServer(String),
    /// `/smp <server>`: the person's own SMP server, once it passed.
    SetServer(String),
    /// `/_show_address 1`: our address, if one was made.
    ShowAddress,
    /// `/_address 1`: make our address.
    MakeAddress,
    /// `/_accept <id>`: accept a contact request.
    Accept(i64),
}

impl Cmd {
    pub fn text(&self) -> String {
        match self {
            Cmd::Network => String::from(NETWORK),
            Cmd::Chats => format!("/_get chats {USER_ID} pcc=on"),
            Cmd::Chat(c) => format!("/_get chat {} count={PAGE}", c.text()),
            Cmd::Older(c, item) => format!("/_get chat {} before={item} count={PAGE}", c.text()),
            Cmd::Send(c, text) => send(c, "", text),
            Cmd::SendTimed(c, text, s) => send(c, &format!(" ttl={s}"), text),
            Cmd::DeleteItem(c, item, all) => {
                let mode = if *all == Everyone::Yes { "broadcast" } else { "internal" };
                format!("/_delete item {} {item} {mode}", c.text())
            }
            Cmd::DeleteChat(c) => format!("/_delete {} full", c.text()),
            Cmd::Timer(contact, ttl) => match ttl {
                Some(s) => format!("/_set prefs @{contact} {{\"timedMessages\":{{\"allow\":\"yes\",\"ttl\":{s}}}}}"),
                None => format!("/_set prefs @{contact} {{\"timedMessages\":{{\"allow\":\"no\"}}}}"),
            },
            Cmd::Read(c) => format!("/_read chat {}", c.text()),
            Cmd::Connect(link) => format!("/connect {link}"),
            Cmd::Invite => format!("/_connect {USER_ID}"),
            Cmd::FilesFolder => format!("/_files_folder {FOLDER}"),
            Cmd::NewGroup(name) => {
                let mut q = String::new();
                push_quoted(&mut q, name);
                format!("/_group {USER_ID} {{\"displayName\":{q},\"fullName\":\"\"}}")
            }
            Cmd::AddMember(g, c) => format!("/_add #{g} {c} member"),
            Cmd::JoinGroup(g) => format!("/_join #{g}"),
            Cmd::LeaveGroup(g) => format!("/_leave #{g}"),
            Cmd::Members(g) => format!("/_members #{g}"),
            Cmd::SendFile(c, name) => {
                let mut path = String::new();
                push_quoted(&mut path, &format!("{FOLDER}/{name}"));
                format!(
                    "/_send {} json [{{\"fileSource\":{{\"filePath\":{path}}},\"msgContent\":{{\"type\":\"file\",\"text\":\"\"}}}}]",
                    c.text()
                )
            }
            Cmd::ReceiveFile(id, name) => format!("/freceive {id} {FOLDER}/{name}"),
            Cmd::TestServer(s) => format!("/smp test {s}"),
            Cmd::SetServer(s) => format!("/smp {s}"),
            Cmd::ShowAddress => format!("/_show_address {USER_ID}"),
            Cmd::MakeAddress => format!("/_address {USER_ID}"),
            Cmd::Accept(id) => format!("/_accept {id}"),
        }
    }
}
