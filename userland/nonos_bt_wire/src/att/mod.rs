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

//! ATT, the attribute protocol: opcodes, requests and responses, errors,
//! UUIDs, the MTU exchange and long values read in blobs.

mod blob;
pub mod error;
mod mtu;
pub mod opcode;
pub mod request;
pub mod response;
pub mod uuid;

pub use blob::read_blob;
pub use mtu::exchange_mtu;
pub use request::*;
pub use response::{ErrorRsp, HandleValue};
pub use uuid::{uuid16, BASE_UUID};
