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

//! The image line, written and read back, at most once in a report.

use nonos_hwreport::parse::{check, Fault};
use nonos_hwreport::report::Report;

const DIGEST: [u8; 32] = [
    0xaf, 0x13, 0x49, 0xb9, 0xf5, 0xf9, 0xa1, 0xa6, 0xa0, 0x40, 0x4d, 0xea, 0x36, 0xdc, 0xc9, 0x49,
    0x9b, 0xcb, 0x25, 0xc9, 0xad, 0xc1, 0x12, 0xb7, 0xcc, 0x9a, 0x93, 0xca, 0xe4, 0x1f, 0x32, 0x62,
];
const HEX: &str = "af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262";

fn wrap(lines: &str) -> String {
    let n = 3 + lines.lines().count();
    format!("NONOS-HWREPORT 1\nbuild c p\nposture confined\n{lines}end {n}\n")
}

#[test]
fn the_image_line_is_the_digest_in_hex_and_parses_back() {
    let mut buf = vec![0u8; 512];
    let mut r = Report::new(&mut buf, b"c", b"p", false);
    r.image(&DIGEST);
    let (n, cut) = r.finish();
    assert!(!cut);
    let text = String::from_utf8(buf[..n].to_vec()).unwrap();
    assert!(text.contains(&format!("\nimage {HEX}\n")), "{text}");
    assert_eq!(check(text.as_bytes()).unwrap().image, 1);
}

#[test]
fn image_fields_by_rule() {
    let upper = HEX.to_ascii_uppercase();
    for (line, good) in [
        (format!("image {HEX}"), true),
        (format!("image {}", &HEX[..63]), false),
        (format!("image {HEX}0"), false),
        (format!("image {upper}"), false),
        (format!("image {HEX} x"), false),
        (format!("image  {HEX}"), false),
        (format!("image {}g", &HEX[..63]), false),
        ("image -".to_string(), false),
    ] {
        let text = wrap(&format!("{line}\n"));
        assert_eq!(check(text.as_bytes()).is_ok(), good, "{line}");
    }
    let twice = wrap(&format!("image {HEX}\nimage {HEX}\n"));
    assert_eq!(check(twice.as_bytes()), Err(Fault::Field(5)), "a report is of one image");
}
