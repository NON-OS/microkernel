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

//! A link shown whole: the one-time invitation the core just made, or the
//! person's address. It is drawn as a QR code above its full text, so it can
//! be scanned from another device or copied, and stays until Esc.

use alloc::string::String;

use super::state::Model;
use crate::proto::cmd::Cmd;

/// The longest link a QR code holds: version 40 at the lowest correction,
/// in byte mode. A longer one is shown as text alone.
pub const CODE_MAX: usize = 2953;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PanelKind {
    /// A one-time link: one person connects with it, once.
    Invitation,
    /// The long-term address: anyone with it may ask to connect.
    Address,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Panel {
    pub kind: PanelKind,
    pub link: String,
}

impl Model {
    /// Ctrl+N: a new one-time invitation, shown when the core makes it.
    pub fn invite(&mut self) {
        self.notice = String::from(super::says::MAKING_LINK);
        self.outbox.push(Cmd::Invite);
    }

    /// Ctrl+D: the address, made first when there is none yet.
    pub fn show_address(&mut self) {
        match &self.address {
            Some(link) => self.panel = Some(Panel { kind: PanelKind::Address, link: link.clone() }),
            None => {
                self.address_asked = true;
                self.notice = String::from(super::says::MAKING_ADDRESS);
                self.outbox.push(Cmd::MakeAddress);
            }
        }
    }

    /// The core said our address; shown when the person asked for it.
    pub(super) fn take_address(&mut self, link: String) {
        if self.address.is_none() {
            self.say_step(super::dev_line::Step::AddressMade);
        }
        if core::mem::take(&mut self.address_asked) {
            self.panel = Some(Panel { kind: PanelKind::Address, link: link.clone() });
        }
        self.address = Some(link);
    }
}
