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

//! The outbox sent over a channel that may go down mid-way, and what a lost
//! channel does to the model: a command the channel went down on is kept,
//! with every one after it, and a channel up again is told the network
//! before anything else, as a new core must be, then asked for the chats.

use alloc::string::String;
use alloc::vec::Vec;
use core::mem::take;

use super::focus::Conn;
use super::state::Model;
use crate::proto::cmd::Cmd;

/// The notice of a message given while the core has not said its chats
/// (flush holds it): it goes once the core has.
pub const HELD: &str = "the message waits until SimpleX is back and has listed its chats";

/// The notice while the core is started again.
pub const LOST: &str = "SimpleX lost its chat program; starting it again";

impl Model {
    /// Each command in the outbox, oldest first, to `send`, which answers
    /// whether the channel is still up after it. The first it answers false
    /// for is kept, with all after it; true when every command went.
    pub fn flush(&mut self, mut send: impl FnMut(&Cmd) -> bool) -> bool {
        let mut cmds = take(&mut self.outbox).into_iter();
        for cmd in cmds.by_ref() {
            // A message waits for a core that has said its chats, so one the
            // core may have sent before it stopped is looked for first.
            let held = self.conn != Conn::Ready && matches!(cmd, Cmd::Send(..));
            if held || !send(&cmd) {
                self.outbox = core::iter::once(cmd).chain(cmds).collect();
                return false;
            }
        }
        true
    }

    /// The channel went down after it was up. The window says so, and the
    /// commands not yet sent wait behind the network and the chat list. A
    /// server being tested or set is tested once more: its answer went with
    /// the channel.
    pub fn lost(&mut self) {
        self.conn = Conn::Offline;
        self.resent = true;
        self.notice = String::from(LOST);
        let kept: Vec<Cmd> = take(&mut self.outbox)
            .into_iter()
            .filter(|c| !matches!(c, Cmd::Network | Cmd::FilesFolder | Cmd::Chats))
            .filter(|c| !matches!(c, Cmd::TestServer(_) | Cmd::SetServer(_)))
            .collect();
        self.outbox = [Cmd::Network, Cmd::FilesFolder, Cmd::Chats].into();
        let server = self.server_again();
        self.outbox.extend(server);
        self.outbox.extend(kept);
    }
}

/// The notice when a message the core may have sent before it stopped is
/// in the chat already.
pub const ALREADY_SENT: &str =
    "a message that was going when SimpleX stopped is in the chat already, so it was not sent again";

impl Model {
    /// The chats are back after a lost channel: the first message waiting
    /// may have gone whole before the core stopped. When it is the last
    /// one written in its chat, it is not sent again, and the window says so.
    pub(super) fn drop_gone(&mut self) {
        if !take(&mut self.resent) {
            return;
        }
        let Some(at) = self.outbox.iter().position(|c| matches!(c, Cmd::Send(..))) else { return };
        let Cmd::Send(chat, text) = &self.outbox[at] else { return };
        let last = self.find(*chat).and_then(|i| self.chats[i].items.last());
        if last.is_some_and(|it| it.sent && it.text == *text) {
            self.outbox.remove(at);
            self.notice = String::from(ALREADY_SENT);
        }
    }
}
