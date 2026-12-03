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

use super::super::bdf::parse_bdf;

#[test]
fn a_location_is_bus_device_function_in_hex_and_nothing_else() {
    assert_eq!(parse_bdf("00:04.0"), Some((0, 0, 4, 0)));
    assert_eq!(parse_bdf("0000:00:04.0"), Some((0, 0, 4, 0)));
    assert_eq!(parse_bdf("0001:3a:1f.7"), Some((1, 0x3a, 0x1f, 7)));
    for bad in [
        "",
        "00:04",
        "04.0",
        "00:20.0",
        "00:04.8",
        "0:0:0:04.0",
        "00:04.0 ",
        " 00:04.0",
        "00:4g.0",
        "10000:00:04.0",
        "000:04.0",
        "00:04.00",
        "+0:04.0",
        "00::04.0",
        "00:04..0",
    ] {
        assert_eq!(parse_bdf(bad), None, "{bad:?}");
    }
}
