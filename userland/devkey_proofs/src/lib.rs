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
//! The keyring developer key files that make no call, compiled from the
//! capsule source so the tests run the code the keyring runs.

extern crate alloc;

#[path = "../../capsule_keyring/src/devkey/audit.rs"]
pub mod audit;
#[path = "../../capsule_keyring/src/devkey/callers.rs"]
pub mod callers;
#[path = "../../capsule_keyring/src/devkey/derive.rs"]
pub mod derive;
#[path = "../../capsule_keyring/src/devkey/flow.rs"]
pub mod flow;
#[path = "../../capsule_keyring/src/devkey/kept.rs"]
pub mod kept;
#[path = "../../capsule_keyring/src/devkey/pending.rs"]
pub mod pending;
#[path = "../../capsule_keyring/src/devkey/publish.rs"]
pub mod publish;
#[path = "../../capsule_keyring/src/devkey/release.rs"]
pub mod release;
#[path = "../../capsule_keyring/src/devkey/serial.rs"]
pub mod serial;
#[path = "../../capsule_keyring/src/wipe.rs"]
pub(crate) mod wipe;
