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

//! What each route reaches, said where it is chosen: a .onion name is
//! reached over Tor only, so the default network's note says so.

use settings_screen_proofs::settings::schema::blocks::network::{DEFAULT_NOTE, NETWORK};

#[test]
fn the_default_network_says_only_tor_reaches_onion_names() {
    let block = NETWORK.iter().find(|b| b.title == "Default network").expect("the block");
    assert_eq!(block.note, Some(DEFAULT_NOTE));
    assert!(DEFAULT_NOTE.ends_with(
        "Tor reaches .onion names too; Nym reaches none, so a SimpleX server on .onion needs Tor."
    ));
}
