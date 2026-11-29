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

//! The way a pull reaches its host, chosen once per run from the default
//! network: Direct to the address resolved here, or through net.anon by the
//! host's name, which the exit resolves, so no lookup leaves in the clear.

/// net.tcp to this address, on the Direct route; or net.anon at this port.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Via {
    Direct([u8; 4]),
    Anon(u32),
}
