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
/// by a newline.
const V1: &str = "12c52dea4fe02124fe29fce0384de58662905ba01739bf0b2f305f4b3e9fe506";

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
