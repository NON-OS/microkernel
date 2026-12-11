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

//! What an ask names, and why an ask or its answer is refused.

use crate::security::workbench::registry::RegistryError;

/// A widening, as the asker named it and the person will see it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Widening {
    Create,
    Grant {
        id: u64,
        grants: u64,
    },
    Allow {
        id: u64,
        port: u32,
    },
    Cred {
        id: u64,
        host: [u8; 32],
    },
    /// A release of an app, signed by the keyring for the Agora once
    /// approved; its name is held beside the ask (publish::app_named).
    Publish {
        release: u64,
        digest: [u8; 32],
        nonce: [u8; 16],
    },
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AskError {
    /// Another ask stands.
    Busy,
    /// An ask was voided recently; try after the wait.
    Wait,
    /// The kernel does not write the screen last, so it cannot show a code
    /// no capsule can read.
    NoTrustedDisplay,
    /// The generator of the kernel gave nothing.
    NoEntropy,
    /// The change would be refused if approved: no such workbench, or the
    /// own rule of the record refuses it.
    Refused,
    /// No such ask, or not one this caller made.
    Unknown,
    /// Still waiting for the person.
    Pending,
    /// The person declined, the answer was wrong, or the ask ran out.
    Declined,
    /// Approved, but the registry refused it when applied.
    Failed(RegistryError),
}
