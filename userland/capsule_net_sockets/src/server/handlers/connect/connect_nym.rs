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

//! `connect_nym`: opens a net.nym session, or E_NO_TRANSPORT if net.nym is absent.

use crate::protocol::E_NO_TRANSPORT;
use crate::{clients::nym, state};

pub fn connect_nym() -> Result<u32, u16> {
    let port = state::nym();
    if port == 0 {
        return Err(E_NO_TRANSPORT);
    }
    nym::open(port)
}
