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

//! RTL8169 client `gate_call`: admits only a calling pid that holds
//! `CAP_DRIVER`, else `AccessDenied`.

use super::error::DriverRtl8169Error;
use crate::services::caps::{has_capability, CAP_DRIVER};

pub(super) fn gate_call() -> Result<u32, DriverRtl8169Error> {
    let pid = match crate::process::current_pid() {
        Some(p) => p,
        None => return Err(DriverRtl8169Error::NoCallerPid),
    };
    if !has_capability(pid, CAP_DRIVER) {
        return Err(DriverRtl8169Error::AccessDenied);
    }
    Ok(pid)
}
