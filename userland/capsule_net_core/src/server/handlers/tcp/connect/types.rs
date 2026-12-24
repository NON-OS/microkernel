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

//! `Endpoint` (remote address and port) and `ConnectOutcome` for CONNECT.

use smoltcp::wire::IpAddress;

#[derive(Clone, Copy)]
pub struct Endpoint {
    pub remote: IpAddress,
    pub port: u16,
}

pub enum ConnectOutcome {
    Ok(u32),
    ConnectFailed,
    TableFull,
    /// No link to connect over: not a table to reap and retry.
    NoLink,
}
