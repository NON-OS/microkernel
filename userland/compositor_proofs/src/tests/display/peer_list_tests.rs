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
//! Every display the compositor tries, and About reads, is on its signed
//! peer list. Both walk the display list of the kernel (displays.rs) and look up
//! each name; a name left off the list was refused with a [CAP-DENY] line
//! at every boot, a driver that does not exist yet as much as one that does.

use crate::displays::DISPLAYS;

/// The names the CAPSULE_IPC_PEERS lists of a Capsule.mk.
fn peers(mk: &str) -> Vec<&str> {
    let line = mk.lines().find_map(|l| l.strip_prefix("CAPSULE_IPC_PEERS")).expect("a list");
    line.trim().trim_start_matches(":=").split_whitespace().collect()
}

#[test]
fn the_compositor_and_about_list_every_display() {
    let lists = [
        ("compositor", include_str!("../../../../compositor/Capsule.mk")),
        ("about", include_str!("../../../../capsule_about/Capsule.mk")),
    ];
    for (who, mk) in lists {
        let listed = peers(mk);
        for name in DISPLAYS {
            assert!(listed.contains(name), "{who} does not list {name}");
        }
    }
}
