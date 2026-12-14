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

//! The enrol of an app imported from another machine, from the record the
//! Terminal answered to its start (release_start.rs): asked of the kernel
//! for the listing shown, collected on each tick while the strip waits,
//! and once enrolled the Terminal asked to start it in the release form.
//! An enrol still on the strip is withdrawn before another start is asked.

use alloc::vec::Vec;

use nonos_terminal_start::{start_release, Enrol};

use super::asked::Asked;
use super::enrol_call;
use super::release_start::{after_apply, after_ask, bound, EnrolSaid, Enrolling, Next};
use super::state::State;

const LOCAL: &[u8] = b"community.";

impl State {
    /// The record `e` the Terminal checked, asked of the kernel when it is
    /// the release the listing shown names.
    pub(super) fn ask_enrol(&mut self, e: &Enrol) {
        let name = self.current().filter(|l| bound(l, e)).and_then(|l| l.id.strip_prefix(LOCAL));
        let Some(name) = name.map(<[u8]>::to_vec) else {
            self.asked = Some(Asked::Enrol(EnrolSaid::OtherRelease));
            return;
        };
        self.withdraw_enrol();
        self.next_enrol(after_ask(enrol_call::ask(&e.record, &name)), name);
    }

    fn next_enrol(&mut self, next: Next, name: Vec<u8>) {
        self.asked = Some(match next {
            Next::Wait(ticket) => {
                self.enrolling = Some(Enrolling { ticket, name });
                Asked::Enrol(EnrolSaid::OnStrip)
            }
            Next::Enrolled => self.send_terminal(&name, start_release),
            Next::Said(said) => Asked::Enrol(said),
        });
    }

    /// The answer of the strip, asked once a tick while it waits. True when
    /// the status line changed.
    pub fn poll_enrol(&mut self) -> bool {
        let Some(e) = self.enrolling.take() else { return false };
        let next = after_apply(enrol_call::apply(e.ticket), e.ticket);
        let changed = next != Next::Wait(e.ticket);
        self.next_enrol(next, e.name);
        changed
    }

    pub fn withdraw_enrol(&mut self) {
        if let Some(e) = self.enrolling.take() {
            let _ = enrol_call::withdraw(e.ticket);
        }
    }
}
