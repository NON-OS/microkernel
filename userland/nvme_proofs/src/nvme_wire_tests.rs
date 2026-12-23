// NONOS Operating System (AGPL-3.0-or-later)
//! Tests of the header of the driver wire: short and mistagged headers are
//! refused, fields come from their offsets, and a reply header reads back.

// The IPC wire header the NVMe capsule speaks, under any bytes.

extern crate alloc;

use crate::nvme_tests::{le16, le32, xorshift};
use crate::protocol::{decode_request, encode_response_header, Request, HDR_LEN};
use alloc::vec::Vec;

// The IPC wire header: decoding never panics, short or mistagged headers are
// rejected, and an encoded response header decodes back to the same fields.

#[test]
fn decode_rejects_short_and_mistagged_headers() {
    for len in 0..HDR_LEN {
        assert!(decode_request(&vec![0xa5u8; len]).is_none());
    }
    let mut hdr = [0u8; HDR_LEN];
    hdr[0..4].copy_from_slice(&0x4e4e_564du32.to_le_bytes());
    hdr[4..6].copy_from_slice(&1u16.to_le_bytes());
    assert!(decode_request(&hdr).is_some());
    let mut bad_magic = hdr;
    bad_magic[0] ^= 1;
    assert!(decode_request(&bad_magic).is_none());
    let mut bad_version = hdr;
    bad_version[4] ^= 1;
    assert!(decode_request(&bad_version).is_none());
}

#[test]
fn decode_never_panics_and_reads_fields_from_their_offsets() {
    for seed in 1..100_000u64 {
        let mut s = seed;
        let blen = (xorshift(&mut s) % 40) as usize;
        let mut buf: Vec<u8> = (0..blen).map(|_| (xorshift(&mut s) & 0xff) as u8).collect();
        // Half the runs get a valid tag so the accepting path is exercised.
        if buf.len() >= 6 && seed % 2 == 0 {
            buf[0..4].copy_from_slice(&0x4e4e_564du32.to_le_bytes());
            buf[4..6].copy_from_slice(&1u16.to_le_bytes());
        }
        if let Some(req) = decode_request(&buf) {
            assert!(buf.len() >= HDR_LEN);
            assert_eq!(req.op, le16(&buf, 6));
            assert_eq!(req.flags, le16(&buf, 8));
            assert_eq!(req.request_id, le32(&buf, 12));
            assert_eq!(req.payload_len, le32(&buf, 16));
        }
    }
}

#[test]
fn encoded_response_headers_decode_back_to_the_request_fields() {
    for seed in 1..20_000u64 {
        let mut s = seed;
        let req = Request {
            op: (xorshift(&mut s) & 0xffff) as u16,
            flags: (xorshift(&mut s) & 0xffff) as u16,
            request_id: (xorshift(&mut s) & 0xffff_ffff) as u32,
            payload_len: 0,
        };
        let payload_len = (xorshift(&mut s) & 0xffff_ffff) as u32;
        let mut out = [0u8; HDR_LEN];
        encode_response_header(&mut out, &req, payload_len);
        let back = decode_request(&out).expect("a response header carries the wire tag");
        assert_eq!(back.op, req.op);
        assert_eq!(back.flags, req.flags);
        assert_eq!(back.request_id, req.request_id);
        assert_eq!(back.payload_len, payload_len);
    }
}
