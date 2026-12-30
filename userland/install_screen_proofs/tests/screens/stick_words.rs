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

//! The stick is started from: the disks screen says so as the restart, the
//! update and the done screens do, and never that it is booted.

use install_screen_proofs::install::ui::screens::disks::{NOTE, RAID};

#[test]
fn the_disks_screen_says_the_stick_is_started_from() {
    assert!(RAID.ends_with("then start from this stick again."), "{RAID}");
    assert!(NOTE.contains("The stick you started from"), "{NOTE}");
    for line in [RAID, NOTE] {
        assert!(!line.contains("boot"), "{line}");
    }
}
