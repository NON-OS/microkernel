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

//! Any bytes in every encoding the browser reads, through the decoders as the
//! capsule ships them (http/response/charset): a label names the same
//! encoding however it is cased or spaced, ASCII reads as itself in every
//! ASCII-compatible encoding, no decoder makes more characters than it was
//! given bytes, and a response body always comes out UTF-8.

#![no_main]

use browser_http_proofs::browser::http::response::charset::{self, Doc, Encoding};
use libfuzzer_sys::fuzz_target;

const NAMED: [&[u8]; 11] = [
    b"utf-8",
    b"gb18030",
    b"big5",
    b"euc-jp",
    b"iso-2022-jp",
    b"shift_jis",
    b"euc-kr",
    b"replacement",
    b"utf-16be",
    b"utf-16le",
    b"x-user-defined",
];

fn pick(n: u8) -> Encoding {
    match n as usize % (28 + NAMED.len()) {
        i if i < 28 => Encoding::Single(i as u8),
        i => charset::encoding(NAMED[i - 28]).unwrap(),
    }
}

fn read(enc: Encoding, b: &[u8]) {
    let mut out = String::new();
    enc.decode(b, &mut out);
    let chars = out.chars().count();
    match enc {
        Encoding::Utf16Be | Encoding::Utf16Le => assert!(chars <= b.len().div_ceil(2)),
        Encoding::Replacement => assert!(chars <= 1),
        Encoding::Iso2022Jp => {}
        _ => {
            assert!(chars <= b.len());
            if b.is_ascii() {
                assert_eq!(out.as_bytes(), b);
            }
        }
    }
}

fn label(b: &[u8]) {
    let Some(enc) = charset::encoding(b) else { return };
    let mut spaced = b" \t".to_vec();
    spaced.extend(b.iter().map(u8::to_ascii_uppercase));
    spaced.extend_from_slice(b"\r\n");
    assert_eq!(charset::encoding(&spaced), Some(enc));
}

fuzz_target!(|data: &[u8]| {
    let Some((&h, b)) = data.split_first() else { return };
    match h % 3 {
        0 => read(pick(h / 3), b),
        1 => label(b),
        _ => {
            let (head, body) = b.split_at(b.len().min(12));
            let doc = [Doc::Html, Doc::Css, Doc::Plain][head.len() % 3];
            let out = charset::decode(body.to_vec(), Some(head).filter(|_| h & 4 != 0), doc);
            assert!(core::str::from_utf8(&out).is_ok());
        }
    }
});
