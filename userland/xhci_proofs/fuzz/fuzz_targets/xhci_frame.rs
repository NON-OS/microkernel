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
//! Any bytes as a request in the inbox of driver.xhci0, read as the driver
//! ships (`protocol/decode.rs`): a header is taken only with the magic and
//! version of the wire, its fields from their offsets; and a body is handed
//! on only when the header names exactly the bytes after it and no more
//! than any request carries. The cap is driven at its edge on every input,
//! with a frame whose length the header names exactly.

#![no_main]

use libfuzzer_sys::fuzz_target;
use xhci_proofs::protocol::{
    decode_request, request_body, Request, HDR_LEN, MAX_REQUEST_PAYLOAD_LEN,
};

fn le16(b: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([b[at], b[at + 1]])
}

fn le32(b: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]])
}

fuzz_target!(|buf: &[u8]| {
    let header = buf.len() >= HDR_LEN && le32(buf, 0) == 0x4E58_4843 && le16(buf, 4) == 1;
    let Some(req) = decode_request(buf) else {
        assert!(!header);
        return;
    };
    assert!(header);
    let fields = (req.op, req.flags, req.request_id, req.payload_len);
    assert_eq!(fields, (le16(buf, 6), le16(buf, 8), le32(buf, 12), le32(buf, 16)));
    let named = req.payload_len as usize;
    let whole = HDR_LEN + named == buf.len() && named <= MAX_REQUEST_PAYLOAD_LEN;
    assert_eq!(request_body(&req, buf), whole.then(|| &buf[HDR_LEN..]));
    let near = MAX_REQUEST_PAYLOAD_LEN - 32 + usize::from(buf[6] & 63);
    let edge = Request { payload_len: near as u32, ..req };
    let frame = vec![0u8; HDR_LEN + near];
    let body = request_body(&edge, &frame);
    assert_eq!(body.map(<[u8]>::len), (near <= MAX_REQUEST_PAYLOAD_LEN).then_some(near));
});
