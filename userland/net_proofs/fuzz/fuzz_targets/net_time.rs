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

//! Any bytes as the two answers the clock is set from: an SNTP reply, read
//! against the nonce of the request it must answer, and the value of an HTTP
//! Date header. Neither panics. A reply taken carries the nonce and gives a
//! time in whole seconds; a date taken is IMF-fixdate, 29 bytes and an
//! optional carriage return, and gives a time inside the years its four
//! digits can name.

#![no_main]

use libfuzzer_sys::fuzz_target;
use net_proofs::htp::date;
use net_proofs::sntp::parse_reply;

/// 0000-01-01 00:00:00 and 9999-12-31 23:59:59 GMT, in Unix seconds.
const FIRST: i64 = -62_167_219_200;
const LAST: i64 = 253_402_300_799;
const DAYS: [&[u8]; 7] = [b"Mon", b"Tue", b"Wed", b"Thu", b"Fri", b"Sat", b"Sun"];
const MONTHS: [&[u8]; 12] = [
    b"Jan", b"Feb", b"Mar", b"Apr", b"May", b"Jun", b"Jul", b"Aug", b"Sep", b"Oct", b"Nov", b"Dec",
];

/// A date in the IMF-fixdate shape, its names and digits taken from `b`, so
/// the calendar and weekday checks are reached and not only the shape.
fn fixdate(b: &[u8]) -> Option<Vec<u8>> {
    let b = b.get(..14)?;
    let d = |i: usize| b'0' + b[i] % 10;
    // "Sun, 06 Nov 1994 08:49:37 GMT": weekday, day, month, year, h:m:s.
    let mut v = Vec::with_capacity(29);
    v.extend_from_slice(DAYS[usize::from(b[0]) % 7]);
    v.extend_from_slice(&[b',', b' ', d(1), d(2), b' ']);
    v.extend_from_slice(MONTHS[usize::from(b[3]) % 12]);
    v.extend_from_slice(&[b' ', d(4), d(5), d(6), d(7), b' ']);
    v.extend_from_slice(&[d(8), d(9), b':', d(10), d(11), b':', d(12), d(13)]);
    v.extend_from_slice(b" GMT");
    Some(v)
}

fuzz_target!(|data: &[u8]| {
    if data.len() >= 8 {
        let mut nonce = [0u8; 8];
        nonce.copy_from_slice(&data[..8]);
        let reply = &data[8..];
        if let Ok(ms) = parse_reply(reply, &nonce) {
            assert_eq!(reply[24..32], nonce);
            assert_eq!(ms % 1000, 0);
        }
        // The reply as its own nonce, so the originate check passes and the
        // timestamp reading behind it is reached.
        if reply.len() == 48 {
            let mut echo = [0u8; 8];
            echo.copy_from_slice(&reply[24..32]);
            let _ = parse_reply(reply, &echo);
        }
    }
    for value in [Some(data.to_vec()), fixdate(data)].into_iter().flatten() {
        if let Some(t) = date::parse(&value) {
            let bare = value.strip_suffix(b"\r").unwrap_or(&value);
            assert!(bare.len() == 29 && (FIRST..=LAST).contains(&t));
        }
    }
});
