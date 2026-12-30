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

//! Waiting for the transport net.nym sits on.

use nonos_libc::{ipc_recv_from, ipc_reply};

use crate::{early, setup};

const OWN_INBOX: u64 = 0;

// The transport this capsule sits on is absent in every profile that does
// not build it, so this wait has no bound. A timed receive parks the
// capsule off the run queue rather than a yield loop keeping a core busy,
// and each request that lands meanwhile is answered (early.rs).
pub fn wait_for_setup() {
    early::wait_with(
        || setup::run().is_ok(),
        |rx| {
            let mut sender = 0u32;
            let n = ipc_recv_from(OWN_INBOX, rx, early::RETRY_BACKOFF_MS, &mut sender, None);
            (n, sender)
        },
        |sender, tx| {
            let _ = ipc_reply(sender, tx);
        },
    );
}
