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

use super::read;

/* net.core, net.l2 and the setup wizard pick their cards by Wired and Wifi
 * alone, so a Lab row is never theirs; and the kernel would refuse them the
 * card if they tried (above). */
#[test]
fn the_stack_picks_its_cards_by_wired_and_wifi_only() {
    for (file, want) in [
        (
            "userland/capsule_net_core/src/setup/candidates.rs",
            "of(Link::Wifi).chain(of(Link::Wired))",
        ),
        ("userland/capsule_net_l2/src/setup/discover.rs", "*link == Link::Wired"),
        ("userland/capsule_setup_wizard/src/network/wired.rs", "*link == Link::Wired"),
    ] {
        let src = read(file);
        assert!(src.contains(want), "{file}");
        assert!(!src.contains("Link::Lab"), "{file} names the lab card");
    }
}
