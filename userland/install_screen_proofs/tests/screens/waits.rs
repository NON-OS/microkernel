// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! How long the full-screen loop waits for a key.

use install_screen_proofs::install::full::wait::{wait_ms, Due};
use nonos_brand::screen::commits::RETRY_MS;

/// Zero is a wait with no deadline: right only when nothing at all is due.
#[test]
fn it_waits_without_end_only_when_nothing_is_due() {
    assert_eq!(wait_ms(Due::default()), 0);
    let due = |busy, keyboard, commit, watch| wait_ms(Due { busy, keyboard, commit, watch });
    for n in 1..16u8 {
        let on = |bit: u8| n & bit != 0;
        assert!(due(on(1), on(2), on(4), on(8)) > 0, "{n}");
    }
    assert_eq!(due(false, false, true, true), RETRY_MS, "a commit owed is not left to the disks");
    assert_eq!(due(true, true, true, true), 1, "a write is never held up");
}
