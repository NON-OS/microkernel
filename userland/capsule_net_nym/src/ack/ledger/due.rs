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

//! The sweep for fragments whose wait has run out: each one resent, or
//! dropped when stale or out of tries.

use alloc::vec::Vec;

use super::book::Ledger;
use super::limits::{Resend, Swept, LEDGER_RECIPIENT, MAX_SENDS};

impl Ledger {
    /// Take every fragment whose wait has run out, for `current` recipient.
    ///
    /// A fragment for a recipient not in `live`, the recipients sessions are
    /// bound to now, is dropped: its session moved to another exit or closed,
    /// and the old one is not asked for anything again. A fragment for another
    /// live recipient is left for its own turn. A fragment that has had all its sends is dropped too. What is
    /// returned is out of the ledger until `sent` puts it back, so a resend
    /// that could not be built is simply not tried again.
    pub fn due(
        &mut self,
        now_ms: i64,
        live: &[[u8; LEDGER_RECIPIENT]],
        current: Option<&[u8; LEDGER_RECIPIENT]>,
        out: &mut Vec<Resend>,
    ) -> Swept {
        let mut swept = Swept::default();
        let mut at = 0;
        while at < self.held.len() {
            let o = &self.held[at];
            let stale = !live.contains(&o.recipient);
            let ready = now_ms >= o.due_ms && current == Some(&o.recipient);
            if !stale && !ready {
                at += 1;
                continue;
            }
            let o = self.held.remove(at);
            self.bytes -= o.fragment.len();
            if stale {
                swept.stale += 1;
            } else if o.sends >= MAX_SENDS {
                swept.given_up += 1;
            } else {
                out.push(Resend {
                    frag_id: o.frag_id,
                    fragment: o.fragment,
                    sends: o.sends,
                    wait_ms: o.wait_ms,
                });
            }
        }
        swept
    }
}
