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

//! What each route reaches, said on setup's route screen: a .onion name is
//! reached over Tor only, which Nym, the default, is not.

use setup_screen_proofs::render::screens::route::REACH;

#[test]
fn the_route_screen_says_only_tor_reaches_onion_names() {
    let line = core::str::from_utf8(REACH).unwrap();
    assert!(line.starts_with("Tor reaches .onion names too; Nym reaches none"), "{line}");
    assert!(line.contains("SimpleX server on .onion needs Tor"), "{line}");
    let source = include_str!("../../../capsule_setup_wizard/src/render/screens/route.rs");
    let after = &source[source.find("const AFTER").expect("the lines under the routes")..];
    assert!(
        after[..after.find("];").unwrap()].contains("REACH"),
        "the line is drawn under the routes"
    );
}
