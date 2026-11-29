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

//! A caller that ended has its conversations ended for it.

use super::super::socks::front::Front;
use super::super::socks::tunnel::Far;
use super::super::socks_fake::fake;
use super::super::socks_frames::{connect_example, HELLO, PID};
use super::on;

#[test]
fn an_ended_callers_conversations_are_ended_for_it() {
    let (mut front, mut t) = (Front::default(), fake());
    t.far = Far::Open;
    for (pid, s) in [(PID, 1), (PID, 2), (PID + 1, 1)] {
        front.serve(&mut t, pid, &on(s, 1, &HELLO));
        front.serve(&mut t, pid, &on(s, 2, &connect_example()));
    }
    front.reap(&mut t, |pid| pid != PID);
    assert_eq!(t.closed.len(), 2, "the two of the caller that ended");
    assert_eq!(front.serve(&mut t, PID + 1, &on(1, 3, b"x")), [0], "the living caller relays on");
    assert_eq!(front.serve(&mut t, PID, &on(1, 2, &[])), [2], "its kept answer is gone too: lost");
}
