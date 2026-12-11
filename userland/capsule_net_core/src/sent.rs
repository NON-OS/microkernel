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

//! The sent ledger: every frame net.core hands to the NIC, counted by
//! destination, in memory only, until the boot ends.

use nonos_libc::mk_uptime_ms;
use nonos_sent_ledger::flow::{read, By};
use nonos_sent_ledger::ledger::Ledger;
use spin::Mutex;

pub static SENT: Mutex<Ledger> = Mutex::new(Ledger::new());

/// Counts `frame` at its milliseconds since boot. A frame too short to name
/// a destination is not counted; the NIC refuses one that short anyway.
pub fn note(frame: &[u8]) {
    let Some(dest) = read(frame) else { return };
    let now = u64::try_from(mk_uptime_ms()).unwrap_or(0);
    SENT.lock().note(By::Core, dest, frame.len(), now);
}
