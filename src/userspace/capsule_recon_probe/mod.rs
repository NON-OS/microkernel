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

//! recon_probe, the scope-checked HTTP probe (userland/capsule_recon_probe),
//! as the terminal runs it: `recon-probe <args>` is spawned through the tool
//! registry with the caller's arguments and the capabilities below, and its
//! output reaches the terminal that started it.
//!
//! A test image can also run it once at boot against a lab server
//! (`nonos-recon-probe-lab`), with the lab's scope, signature and trust root
//! seeded by vfs's `seed-recon-lab` feature. Neither is in a standard image.

pub(crate) mod embed;
#[cfg(feature = "nonos-recon-probe-lab")]
mod lab;

#[cfg(feature = "nonos-recon-probe-lab")]
pub use lab::run_lab;

use crate::capabilities::Capability;

/// The service the probe runs as, and its reply inbox. The manifest built by
/// userland/capsule_recon_probe/Capsule.mk names the same endpoints.
pub(crate) const SERVICE_NAME: &str = "tool.recon-probe";
pub(crate) const SERVICE_PORT: u32 = 5210;
pub(crate) const REPLY_INBOX: &str = "endpoint.tool.recon-probe.reply";
pub(crate) const REPLY_PORT: u32 = 5211;

/// CoreExec, Network for its sockets through net.sockets, IPC, Memory, and
/// FileSystem for the scope, its signature, the trust root and the audit log
/// through vfs. Nothing else: it starts no process and touches no device.
pub(crate) const CAPS: u64 = Capability::CoreExec.bit()
    | Capability::Network.bit()
    | Capability::IPC.bit()
    | Capability::Memory.bit()
    | Capability::FileSystem.bit();
