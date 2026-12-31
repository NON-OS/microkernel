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

//! The endpoints the personality answers on in each role it is spawned for.

use crate::capabilities::Capability;

/// Each role is its own live process with its own endpoints: two of them
/// announcing one endpoint is a race over which answers.
pub(super) struct Role {
    pub name: &'static str,
    pub port: u32,
    pub inbox: &'static str,
    pub reply_port: u32,
    pub tag: &'static [u8],
    /// Optional capabilities this role asks for beyond LINUX_CAPS. The
    /// manifest declares them optional, so a role that does not ask runs
    /// without them.
    pub extra_caps: u64,
}

pub(super) const INSTALL: Role = Role {
    name: "app.linux.install",
    port: 4938,
    inbox: "endpoint.app.linux.install.reply",
    reply_port: 4939,
    tag: b"[LINUX-INSTALL] elf error:",
    // A package mirror is reached through net.sockets, which serves only
    // holders of Network. LocalSign vouches for what it installed, and for a
    // market program's policy; no other role holds it. StreamImport lets it
    // start the model fetcher, which holds it, within its own capabilities
    // (MkToolRun's bound); no other role holds that either.
    extra_caps: Capability::Network.bit()
        | Capability::LocalSign.bit()
        | Capability::StreamImport.bit(),
};

pub(super) const RUN: Role = Role {
    name: "app.linux.run",
    port: 4942,
    inbox: "endpoint.app.linux.run.reply",
    reply_port: 4943,
    tag: b"[LINUX-RUN] elf error:",
    // A guest's own sockets are the socket model's to grant, not this. The
    // keyring is where a kept home's key is had (keep/ring.rs), and it
    // answers this role its two home operations alone; no other role holds it.
    extra_caps: Capability::Keyring.bit(),
};

/// The personality the terminal's `linux` command starts, parented to the
/// terminal so the program's output reaches its window through the
/// personality's mirrored stdout. One runs at a time: a second is refused its
/// endpoint while the first holds it.
pub(super) const KEEP: Role = Role {
    name: "app.linux.keep",
    port: 5188,
    inbox: "endpoint.app.linux.keep.reply",
    reply_port: 5189,
    tag: b"[LINUX-KEEP] elf error:",
    // It feeds a kept home's sealed files to the data volume for the run
    // role beside it, and holds no other right the run role lacks: no
    // Network, no LocalSign, no Keyring, so never a key to what it writes.
    extra_caps: Capability::StreamImport.bit(),
};

pub(super) const TERMINAL: Role = Role {
    name: "app.linux.term",
    port: 5100,
    inbox: "endpoint.app.linux.term.reply",
    reply_port: 5101,
    tag: b"[LINUX-TERM] elf error:",
    extra_caps: 0,
};
