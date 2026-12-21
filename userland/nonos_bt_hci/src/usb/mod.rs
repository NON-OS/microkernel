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

//! HCI over USB (H2): the interface and endpoints found in the
//! descriptors, and commands, events and ACL data on their pipes.

mod descriptor;
mod endpoint;
mod h2;
mod h2_transport;
mod joiner;
mod pipes;

pub use descriptor::{find, BtInterface, CLASS};
pub use endpoint::{Endpoint, Role};
pub use h2::UsbHci;
pub use joiner::Joiner;
pub use pipes::{Setup, UsbPipes, COMMAND};
