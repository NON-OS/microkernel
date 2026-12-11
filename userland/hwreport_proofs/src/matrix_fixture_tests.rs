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

//! The fixtures tools/hwmatrix reads into matrix rows are read alike by the
//! Rust parser: the two good reports pass and the two with a planted MAC or
//! serial are refused, at the line where the Python reader refuses them.

use nonos_hwreport::parse::{check, Fault};

const DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../tools/hwmatrix/fixtures/");

fn read(name: &str) -> Vec<u8> {
    std::fs::read(format!("{DIR}{name}")).expect("a fixture")
}

#[test]
fn the_good_fixtures_parse() {
    let full = check(&read("hwreport-full.txt")).expect("the full fixture parses");
    assert_eq!((full.driver, full.image, full.bench, full.tpm), (2, 1, 2, 1));
    check(&read("hwreport-bare.txt")).expect("the bare fixture parses");
}

#[test]
fn the_planted_fixtures_are_refused_at_their_line() {
    for (name, value) in [
        ("hwreport-planted-mac.txt", &b"52:54:00:12:34:56"[..]),
        ("hwreport-planted-serial.txt", b"S4EWNX0R123456"),
    ] {
        let text = read(name);
        let lines: Vec<&[u8]> = text.split(|b| *b == b'\n').collect();
        let at = lines.iter().position(|l| l.windows(value.len()).any(|w| w == value));
        assert_eq!(check(&text), Err(Fault::Field(at.expect("the planted line") + 1)), "{name}");
    }
}
