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

//! Files in a chat. `/file <name>` sends a file already in the core's files
//! folder (box_file.rs), by a name the box takes; `/save` takes the newest
//! file the open chat was offered into that folder, under a name made safe
//! for the box. What the core says of a file as it moves replaces what the
//! chat showed, and a file received whole is said in the header.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use super::box_file::{box_name, safe_name};
use super::state::Model;
use crate::proto::chat::ChatItem;
use crate::proto::cmd::Cmd;
use crate::proto::file::{FileInfo, FileState, Why};

pub const NO_OFFER: &str = "no file is offered in this chat";
pub const NOT_A_NAME: &str = "a file's name is 1 to 96 bytes, with no /, no .. and no leading dot";

/// How a file shows in its message: its name, its size in the unit that
/// reads at a glance, and where it stands.
pub fn file_line(f: &FileInfo) -> String {
    format!(
        "file {} ({}), {}",
        f.name,
        super::keep::bytes_words(f.size.max(0) as u64),
        state_words(f.state)
    )
}

/// Where a file stands, in plain words.
pub fn state_words(s: FileState) -> String {
    String::from(match s {
        FileState::Offered => "offered; /save takes it",
        FileState::Receiving => "receiving",
        FileState::Received => "in the files folder",
        FileState::Sending => "sending",
        FileState::Sent => "sent",
        FileState::Stopped => "stopped",
        FileState::Waiting(w) => return format!("waiting: {}; SimpleX keeps trying", why_words(w)),
        FileState::NotReceived(w) => return format!("not received: {}", why_words(w)),
        FileState::NotSent(Why::Expired) => "not sent: the file server refused it",
        FileState::NotSent(w) => return format!("not sent: {}", why_words(w)),
    })
}

/// Why a file waits or ended without it, in plain words.
pub fn why_words(w: Why) -> &'static str {
    match w {
        Why::Expired => "the file server no longer has it; it expired or the sender took it back",
        Why::Missing => "the file is not there",
        Why::Blocked => "the file server blocked it",
        Why::Unreachable => "the file server cannot be reached",
        Why::OldServer => "the file server speaks another version",
        Why::Other => "SimpleX could not move it",
    }
}

impl Model {
    /// `/file <name>`: sends the file of that name in the files folder.
    pub(super) fn send_file(&mut self, name: &str) {
        let Some(chat) = self.selected else { return };
        if !box_name(name) {
            self.notice = String::from(NOT_A_NAME);
            return;
        }
        self.outbox.push(Cmd::SendFile(chat, String::from(name)));
        self.notice = format!("sending {name}");
    }

    /// `/save`: takes the newest file offered in the open chat.
    pub(super) fn save_file(&mut self) {
        let offered = self.current().and_then(|c| {
            c.items
                .iter()
                .rev()
                .find_map(|i| i.file.as_ref().filter(|f| f.state == FileState::Offered))
        });
        let Some(f) = offered.cloned() else {
            self.notice = String::from(NO_OFFER);
            return;
        };
        let Some(name) = safe_name(&f.name).or_else(|| safe_name(&format!("file-{}", f.id))) else {
            return;
        };
        self.outbox.push(Cmd::ReceiveFile(f.id, name.clone()));
        self.notice = format!("saving {} to the files folder", crate::proto::clean::quoted(&name));
    }

    /// The core moved files on: each item takes the place of what was shown.
    pub(super) fn files_moved(&mut self, items: Vec<ChatItem>) {
        for ci in items {
            if let Some(f) = &ci.item.file {
                match f.state {
                    FileState::Received => {
                        self.notice = format!(
                            "{} is in the files folder",
                            crate::proto::clean::quoted(&f.name)
                        );
                        self.say_step(super::dev_line::Step::FileDone);
                    }
                    FileState::Waiting(_) | FileState::NotReceived(_) | FileState::NotSent(_) => {
                        self.notice = format!(
                            "{}: {}",
                            crate::proto::clean::quoted(&f.name),
                            state_words(f.state)
                        );
                    }
                    _ => {}
                }
            }
            if let Some(at) = self.find(ci.chat) {
                let _ = self.chats[at].put(ci.item);
            }
        }
    }
}
