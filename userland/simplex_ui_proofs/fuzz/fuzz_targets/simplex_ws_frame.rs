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

//! Any bytes as what the stream from the SimpleX core has brought so far,
//! read by `take` of `capsule_simplex_ui/src/link/ws_read.rs` as it ships,
//! against an independent reading of RFC 6455 framing: no frame is taken
//! before its header, key and data have all come, and then exactly that
//! frame is taken off the front, the rest left as it was; its data is
//! unmasked with its key and read by its opcode, text only as UTF-8; a
//! frame declaring more than `FRAME_MAX` bytes is refused once its header
//! is in, taking nothing; and a frame the window writes reads back.

#![no_main]

use libfuzzer_sys::fuzz_target;
use simplex_ui_proofs::link::ws_frame;
use simplex_ui_proofs::link::ws_read::{take, Got, FRAME_MAX};

/// The frame at the front of `b` by RFC 6455 section 5.2: what it reads as
/// and how many bytes it takes, or None until it has all come.
fn model(b: &[u8]) -> Option<(Got, usize)> {
    let (op, masked, short) = (*b.first()? & 0x0f, *b.get(1)? & 0x80 != 0, b[1] & 0x7f);
    let (len, at) = match short {
        126 => (u64::from(u16::from_be_bytes(b.get(2..4)?.try_into().ok()?)), 4),
        127 => (u64::from_be_bytes(b.get(2..10)?.try_into().ok()?), 10),
        n => (u64::from(n), 2),
    };
    if len > FRAME_MAX as u64 {
        return Some((Got::TooLong, 0));
    }
    let key = if masked { b.get(at..at + 4)? } else { &[0u8; 4][..] };
    let start = at + if masked { 4 } else { 0 };
    let data: Vec<u8> = b
        .get(start..start + len as usize)?
        .iter()
        .zip(key.iter().cycle())
        .map(|(x, k)| x ^ k)
        .collect();
    let got = match op {
        1 => String::from_utf8(data).map_or(Got::Other, Got::Text),
        9 => Got::Ping(data),
        8 => Got::Closed,
        _ => Got::Other,
    };
    Some((got, start + len as usize))
}

fuzz_target!(|data: &[u8]| {
    let Some((&pick, rest)) = data.split_first() else { return };
    // Under the low bit the bytes after the mask key are a text the window
    // writes as a frame, with the rest of the input behind it.
    if pick & 1 != 0 && rest.len() >= 4 {
        let (mask, tail) = rest.split_at(4);
        let (text, behind) = tail.split_at(tail.len() / 2);
        let text = String::from_utf8_lossy(text);
        let mut buf = ws_frame::text(&text, mask.try_into().unwrap());
        buf.extend_from_slice(behind);
        assert_eq!(
            take(&mut buf),
            Some(Got::Text(text.into_owned())),
            "a frame written reads back"
        );
        assert_eq!(buf, behind, "only the frame taken");
        return;
    }
    let mut buf = rest.to_vec();
    let (want, taken) = match model(rest) {
        Some((g, n)) => (Some(g), n),
        None => (None, 0),
    };
    assert_eq!(take(&mut buf), want, "the frame read");
    assert_eq!(buf, rest[taken..], "the bytes left behind");
});
