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

//! NRC v1 frozen as an interface (release row P2). spec.rs fails when the
//! code and abi/receipt_chain.toml differ; this fails when both change
//! together: version 1 table, its comments left out, must hash to the
//! value pinned here. A layout change is a new version (the table
//! rule), and that version pins its own table.

use nonos_receipt::VERSION;

const SPEC: &str = include_str!("../../../abi/receipt_chain.toml");
/// BLAKE3 of the table of version 1 without its comment lines, each line ended
/// by a newline. It covers the [recipe] table too, which says what the
/// 32 bytes of recipe_digest are a hash of and changes no byte of a link.
const V1: &str = "d3b4ce6ad06ab24f391a54c2ef334e615f01bee7228ea9148a69f1b386797c2e";

fn layout() -> String {
    SPEC.lines().filter(|l| !l.trim_start().starts_with('#')).fold(String::new(), |mut s, l| {
        s.push_str(l);
        s.push('\n');
        s
    })
}

#[test]
fn version_1s_layout_is_frozen() {
    assert_eq!(VERSION, 1, "a new version pins its own table here");
    let got = blake3::hash(layout().as_bytes()).to_hex();
    assert_eq!(
        got.as_str(),
        V1,
        "abi/receipt_chain.toml v1 changed: a layout change is a new version"
    );
}
