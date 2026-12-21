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

//! Any bytes as each launch message: whatever a reader takes, its writer
//! makes again byte for byte, and a list writes and reads back unchanged.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nonos_launch_proto::*;

fn reply_again(b: &[u8], asked: Option<u32>) {
    let Ok(reply) = read_list_reply(b, asked) else { return };
    let mut out = [0u8; LIST_REPLY_MAX];
    let n = if reply.unchanged() {
        assert_eq!(asked, Some(reply.generation));
        write_unchanged(&mut out, reply.generation).unwrap()
    } else {
        let mut w = ListWriter::new(&mut out, reply.generation).unwrap();
        reply.entries().for_each(|e| w.push(e).unwrap());
        w.finish()
    };
    assert_eq!(&out[..n], b);
}

fn list_round(gen: u32, data: &[u8]) {
    let mut out = [0u8; LIST_REPLY_MAX];
    let Ok(mut w) = ListWriter::new(&mut out, gen) else { return assert_eq!(gen, 0) };
    let mut sent = Vec::new();
    for chunk in data.chunks(8) {
        let kind = [Kind::App, Kind::Tool, Kind::Installed][chunk[0] as usize % 3];
        let e = Entry { kind, open: chunk[0] & 4 != 0, label: &chunk[1..] };
        if w.push(e).is_ok() {
            sent.push(e);
        }
    }
    let n = w.finish();
    let back = read_list_reply(&out[..n], None).unwrap();
    assert_eq!(back.generation, gen);
    assert!(back.entries().eq(sent.iter().copied()));
}

fuzz_target!(|data: &[u8]| {
    let Some((&op, b)) = data.split_first() else { return };
    let asked = b.get(..4).map(|g| u32::from_le_bytes(g.try_into().unwrap()));
    match op % 5 {
        0 => {
            if let Ok(label) = read_launch_request(b) {
                assert!(!label.is_empty() && label.len() <= LABEL_MAX);
            }
        }
        1 => {
            if let Ok((status, words)) = read_launch_reply(b) {
                let mut out = [0u8; LAUNCH_REPLY_MAX];
                let n = write_launch_reply(&mut out, status, words).unwrap();
                assert_eq!(&out[..n], b);
            }
        }
        2 => match read_list_request(b) {
            Ok(None) => assert!(b.is_empty()),
            Ok(Some(g)) => assert!(g != 0 && b.len() == 4 && asked == Some(g)),
            Err(_) => assert!(!b.is_empty()),
        },
        3 => reply_again(b, asked.filter(|_| op & 8 != 0)),
        _ => list_round(asked.unwrap_or(0), b.get(4..).unwrap_or(&[])),
    }
});
