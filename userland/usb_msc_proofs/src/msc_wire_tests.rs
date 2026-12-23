// NONOS Operating System (AGPL-3.0-or-later)
//! Tests of the driver wire: a frame is taken only exactly framed, its
//! payload stays in bounds, and a reply header parses back.

// The wire header frames its payload exactly, whatever bytes arrive.

extern crate alloc;

use crate::protocol::{parse, Request, HDR_LEN, MAGIC, VERSION};
use crate::tests::msc_tests::xorshift;
use alloc::vec::Vec;

// Wire protocol: the header must frame the payload exactly, and the returned
// payload slice is the region after the header, nothing more.

#[test]
fn wire_parse_demands_exact_framing() {
    let frame = |payload: &[u8]| {
        let mut buf = vec![0u8; HDR_LEN + payload.len()];
        buf[0..4].copy_from_slice(&MAGIC.to_le_bytes());
        buf[4..6].copy_from_slice(&VERSION.to_le_bytes());
        buf[6..8].copy_from_slice(&5u16.to_le_bytes());
        buf[12..16].copy_from_slice(&77u32.to_le_bytes());
        buf[16..20].copy_from_slice(&(payload.len() as u32).to_le_bytes());
        buf[HDR_LEN..].copy_from_slice(payload);
        buf
    };
    let buf = frame(&[1, 2, 3]);
    let (req, payload) = parse(&buf).expect("an exactly framed request parses");
    assert_eq!(req.op, 5);
    assert_eq!(req.request_id, 77);
    assert_eq!(payload, &[1, 2, 3]);

    // A trailing byte or a short payload breaks the frame.
    let mut long = frame(&[1, 2, 3]);
    long.push(0);
    assert!(parse(&long).is_none());
    let mut short = frame(&[1, 2, 3]);
    short.pop();
    assert!(parse(&short).is_none());
    let mut bad_magic = frame(&[]);
    bad_magic[0] ^= 1;
    assert!(parse(&bad_magic).is_none());
    let mut bad_version = frame(&[]);
    bad_version[4] ^= 1;
    assert!(parse(&bad_version).is_none());
    for len in 0..HDR_LEN {
        assert!(parse(&vec![0u8; len]).is_none());
    }
}

#[test]
fn wire_parse_never_panics_and_payloads_stay_in_bounds() {
    for seed in 1..100_000u64 {
        let mut s = seed;
        let blen = (xorshift(&mut s) % 64) as usize;
        let mut buf: Vec<u8> = (0..blen).map(|_| (xorshift(&mut s) & 0xff) as u8).collect();
        if buf.len() >= HDR_LEN && seed % 2 == 0 {
            buf[0..4].copy_from_slice(&MAGIC.to_le_bytes());
            buf[4..6].copy_from_slice(&VERSION.to_le_bytes());
        }
        if let Some((_, payload)) = parse(&buf) {
            assert_eq!(payload.len(), buf.len() - HDR_LEN);
            assert_eq!(payload, &buf[HDR_LEN..]);
        }
    }
}

#[test]
fn a_response_header_parses_back_when_framed() {
    let req = Request { op: 4, flags: 0, request_id: 31 };
    let mut out = vec![0u8; HDR_LEN + 4];
    crate::protocol::response_header(&mut out, &req, 4);
    crate::protocol::write_status(&mut out, -22);
    let (back, payload) = parse(&out).expect("a framed response parses");
    assert_eq!(back.op, 4);
    assert_eq!(back.request_id, 31);
    assert_eq!(i32::from_le_bytes([payload[0], payload[1], payload[2], payload[3]]), -22);
}
