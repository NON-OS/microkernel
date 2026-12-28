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

use nonos_libc::{slice::into::irq_poll_into, IrqPollOut};

use crate::queue::Fault;
use crate::setup::POLLED;

/// The interrupt sequence as it stands, for a wait to start from.
pub(super) fn read_seq(grant: u64) -> Result<u64, Fault> {
    if grant == POLLED {
        return Ok(0);
    }
    let mut out = IrqPollOut { seq: 0, overflow: 0 };
    if irq_poll_into(grant, &mut out) < 0 {
        return Err(Fault::Wait);
    }
    Ok(out.seq)
}
