// NONOS Operating System (AGPL-3.0-or-later)

//! The segment net.tcp writes for every TCP send, against RFC 9293 3.1: the
//! ports, sequence and acknowledgment numbers, a data offset that counts the
//! options, the flags and window, an urgent pointer of zero, and a checksum
//! over the pseudo-header and the whole segment. Each segment built is read
//! back by the capsule parser.

use crate::tcp::build::{build, BuildError, BuildRequest};
use crate::tcp::checksum::compute;
use crate::tcp::parse::parse;

const SRC: [u8; 4] = [10, 0, 2, 15];
const DST: [u8; 4] = [10, 0, 2, 2];

fn request<'a>(options: &'a [u8], payload: &'a [u8]) -> BuildRequest<'a> {
    BuildRequest {
        src: SRC,
        dst: DST,
        src_port: 40000,
        dst_port: 443,
        seq: 0x0102_0304,
        ack: 0x0a0b_0c0d,
        flags: 0x18,
        window: 29200,
        options,
        payload,
    }
}

#[test]
fn the_header_holds_the_fields_rfc_9293_lays_out() {
    let mut out = [0u8; 64];
    let n = build(&request(&[], b"hi"), &mut out).ok().expect("fits");
    let h = &out[..20];
    assert_eq!(n, 22);
    assert_eq!((u16::from_be_bytes([h[0], h[1]]), u16::from_be_bytes([h[2], h[3]])), (40000, 443));
    assert_eq!(u32::from_be_bytes([h[4], h[5], h[6], h[7]]), 0x0102_0304);
    assert_eq!(u32::from_be_bytes([h[8], h[9], h[10], h[11]]), 0x0a0b_0c0d);
    assert_eq!((h[12], h[13]), (5 << 4, 0x18), "five words, no reserved bits");
    assert_eq!(u16::from_be_bytes([h[14], h[15]]), 29200);
    assert_eq!(&h[18..20], &[0, 0], "no urgent pointer");
    assert_eq!(compute(&SRC, &DST, &out[..n]), 0, "the checksum seals it");
}

#[test]
fn options_widen_the_data_offset_and_read_back() {
    let options = [2, 4, 0x05, 0xb4, 1, 3, 3, 7];
    let mut out = [0u8; 64];
    let n = build(&request(&options, b"x"), &mut out).ok().expect("fits");
    assert_eq!((n, out[12] >> 4), (29, 7));
    let (h, body) = parse(&SRC, &DST, &out[..n]).ok().expect("parses");
    assert_eq!((h.mss, h.wscale, body), (Some(1460), Some(7), &b"x"[..]));
}

#[test]
fn every_segment_built_reads_back_as_built() {
    let mut s = 0x9293_0031u32;
    for _ in 0..20_000 {
        s ^= s << 13;
        s ^= s >> 17;
        s ^= s << 5;
        let payload: Vec<u8> = (0..s % 1460).map(|i| (s >> (i % 24)) as u8).collect();
        let mut req = request(&[], &payload);
        (req.seq, req.ack, req.flags, req.window) = (s, !s, (s >> 3) as u8 & 0x3f, (s >> 7) as u16);
        let mut out = vec![0u8; 20 + payload.len()];
        let n = build(&req, &mut out).ok().expect("fits");
        let (h, body) = parse(&SRC, &DST, &out[..n]).ok().expect("parses");
        assert_eq!(
            (h.seq, h.ack, h.flags, h.window, body),
            (req.seq, req.ack, req.flags, req.window, &payload[..])
        );
        let other = [10, 0, 2, 3];
        assert!(parse(&SRC, &other, &out[..n]).is_err(), "the pseudo-header is covered");
    }
}

#[test]
fn bad_options_or_a_short_buffer_are_refused_with_nothing_written() {
    for options in [&[1u8, 1, 1][..], &[1u8; 44][..], &[1u8; 6][..]] {
        let mut out = [0u8; 128];
        assert!(matches!(build(&request(options, b""), &mut out), Err(BuildError::BadOptions)));
        assert_eq!(out, [0u8; 128], "{} bytes of options", options.len());
    }
    let mut out = [0u8; 40];
    assert!(build(&request(&[1u8; 40], b""), &mut [0u8; 60]).is_ok(), "40 bytes is the most");
    assert!(matches!(build(&request(&[], &[0u8; 21]), &mut out), Err(BuildError::OutputTooSmall)));
    assert_eq!(out, [0u8; 40]);
}
