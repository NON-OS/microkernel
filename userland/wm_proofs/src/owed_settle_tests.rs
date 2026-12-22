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
//! A KEYS notice settled for one window (focus/owed_keys.rs) leaves every
//! other notice owed: its owner's other windows, and another owner's window
//! of the same id.

use crate::focus::owed_keys::{Owed, OwedKeys};

const GUEST: u32 = 40;
const WINDOW: u32 = 0x4C4E_0001;

#[test]
fn a_notice_settled_for_one_window_leaves_its_owners_others_owed() {
    let mut owed = OwedKeys::new();
    for (owner_pid, window_id) in [(GUEST, WINDOW), (GUEST, WINDOW + 1), (GUEST + 1, WINDOW)] {
        owed.owe(Owed { owner_pid, window_id, has: true });
    }
    owed.settled(GUEST, WINDOW);
    let mut left = Vec::new();
    owed.offer_again(|o| {
        left.push((o.owner_pid, o.window_id));
        true
    });
    left.sort_unstable();
    assert_eq!(left, [(GUEST, WINDOW + 1), (GUEST + 1, WINDOW)]);
}
