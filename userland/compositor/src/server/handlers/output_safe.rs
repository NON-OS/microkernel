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

//! OUTPUT_SAFE (0x0026), from the shell only: which outputs their driver
//! lit on a safe mode, as a u32 with a bit an output, output 0 lowest
//! (display/safe_rule.rs). Empty body; `E_PERM` from anyone else.

use crate::protocol::{Request, E_PERM};
use crate::server::respond;
use crate::state::Context;

pub fn handle(
    ctx: &Context,
    sender: u32,
    req: &Request,
    tx: &mut [u8],
) -> Result<(), &'static str> {
    if !super::shell_only::from_shell(sender) {
        return respond::status(sender, req, E_PERM, tx);
    }
    respond::status_payload(sender, req, 0, &ctx.safe_mode.to_le_bytes(), tx)
}
