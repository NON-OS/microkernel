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

//! IPv4 in net.ip: addresses, header build and parse, and the checksum.

mod addr;
mod build;
mod checksum;
mod header;
mod parse;

pub use addr::{same_subnet, source_ok, Ipv4Addr};
pub use build::{build, BuildRequest};
pub use checksum::{fold, seal_at};
pub use parse::parse;
