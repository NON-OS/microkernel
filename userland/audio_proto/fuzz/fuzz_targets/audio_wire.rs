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

//! Any bytes as each audio message: whatever a reader takes, its writer
//! makes again, and a writer given too little room writes nothing.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nonos_audio_proto::*;

fn volume_again(b: &[u8], rid: u32) {
    let taken = read_volume_request(b);
    let ok = b.len() >= 4 && b[0] <= VOLUME_MAX && b[1] <= 1;
    assert_eq!(taken.is_some(), ok);
    if let Some(v) = taken {
        let mut out = [0u8; VOLUME_MSG_LEN];
        assert_eq!(volume_request(&mut out, rid, v), VOLUME_MSG_LEN);
        assert_eq!(out[HDR_LEN..HDR_LEN + 2], b[..2]);
        assert_eq!(read_volume_request(&out[HDR_LEN..]), Some(v));
    }
    match read_volume_reply(b) {
        Ok(v) => {
            let mut out = [0u8; VOLUME_REPLY_LEN];
            assert_eq!(volume_reply(&mut out, rid, E_OK, v), VOLUME_REPLY_LEN);
            assert_eq!(out[HDR_LEN..VOLUME_REPLY_LEN - 2], b[HDR_LEN..VOLUME_REPLY_LEN - 2]);
        }
        Err(e) => assert!(e != E_OK),
    }
}

fn status_again(b: &[u8], rid: u32) {
    if let Some((code, flags)) = read_output_status(b) {
        let mut out = [0u8; OUTPUT_REPLY_LEN];
        assert_eq!(output_status_reply(&mut out, rid, code, flags), OUTPUT_REPLY_LEN);
        assert_eq!(out[HDR_LEN..], b[HDR_LEN..OUTPUT_REPLY_LEN]);
        assert_eq!(read_output_status(&out), Some((code, flags)));
    }
    let code = rid % 10;
    assert!(!output_message(code).is_empty() && !output_short(code).is_empty());
    assert_eq!(is_output_message(output_message(code)), code <= OUTPUT_NOT_ANSWERING);
}

fn writers_fit(room: usize, rid: u32, b: &[u8]) {
    let mut out = [0u8; 64];
    let out = &mut out[..room];
    let v = MasterVolume { level: b.first().copied().unwrap_or(0), muted: rid & 1 != 0 };
    let sizes = [
        (tone_request(out, rid, rid, rid, rid as u16), TONE_MSG_LEN),
        (
            volume_request(out, rid, v),
            if v.level <= VOLUME_MAX { VOLUME_MSG_LEN } else { usize::MAX },
        ),
        (volume_query(out, rid), HDR_LEN),
        (volume_reply(out, rid, rid as i32, v), VOLUME_REPLY_LEN),
        (output_status_request(out, rid), HDR_LEN),
        (output_status_reply(out, rid, rid, rid), OUTPUT_REPLY_LEN),
    ];
    for (wrote, needs) in sizes {
        assert_eq!(wrote, if room >= needs { needs } else { 0 });
    }
}

fuzz_target!(|data: &[u8]| {
    let Some((head, b)) = data.split_first_chunk::<5>() else { return };
    let rid = u32::from_le_bytes([head[1], head[2], head[3], head[4]]);
    match head[0] % 3 {
        0 => volume_again(b, rid),
        1 => status_again(b, rid),
        _ => writers_fit(head[0] as usize % 65, rid, b),
    }
});
