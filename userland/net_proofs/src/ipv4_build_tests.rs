// NONOS Operating System (AGPL-3.0-or-later)

//! The IPv4 header net.ip writes for every datagram it sends, against RFC
//! 791: version 4 and five header words, Don't Fragment with no offset, TTL
//! 64 unless one is given, a checksum that folds to zero, and nothing past
//! 65535 bytes. Each datagram built is read back by the capsule parser.

use crate::ipv4::build::{build, BuildError, BuildRequest};
use crate::ipv4::checksum::{fold, seal_at};
use crate::ipv4::parse::parse;

const SRC: [u8; 4] = [10, 0, 2, 15];
const DST: [u8; 4] = [10, 0, 2, 2];

fn request(payload: &[u8], ttl: u8) -> BuildRequest<'_> {
    BuildRequest { src: SRC, dst: DST, protocol: 6, identification: 0x1234, ttl, payload }
}

#[test]
fn the_header_holds_the_fields_rfc_791_fixes() {
    let mut out = [0u8; 64];
    let n = build(&request(b"abc", 0), &mut out).ok().expect("fits");
    let h = &out[..20];
    assert_eq!((n, h[0], h[1]), (23, 0x45, 0), "version 4, five words, no TOS");
    assert_eq!(u16::from_be_bytes([h[2], h[3]]), 23, "the total length");
    assert_eq!(u16::from_be_bytes([h[4], h[5]]), 0x1234, "the identification");
    assert_eq!(u16::from_be_bytes([h[6], h[7]]), 0x4000, "Don't Fragment, offset 0");
    assert_eq!((h[8], h[9]), (64, 6), "the default TTL and the protocol");
    assert_eq!((&h[12..16], &h[16..20]), (&SRC[..], &DST[..]));
    assert_eq!(fold(h), 0, "the checksum seals the header");
    assert_eq!(&out[20..23], b"abc");
}

#[test]
fn a_header_built_over_old_bytes_holds_none_of_them() {
    let mut out = [0xFFu8; 32];
    build(&request(b"", 0), &mut out).ok().expect("fits");
    assert_eq!(out[1], 0, "no TOS left behind");
    let mut h = [0x45u8; 20];
    seal_at(&mut h, 10);
    assert_eq!(fold(&h), 0, "an old checksum is not summed in");
}

#[test]
fn a_ttl_given_is_kept() {
    let mut out = [0u8; 32];
    build(&request(b"", 1), &mut out).ok().expect("fits");
    assert_eq!(out[8], 1);
}

#[test]
fn every_datagram_built_reads_back_as_built() {
    let mut s = 0x0791_0001u32;
    for _ in 0..20_000 {
        s ^= s << 13;
        s ^= s >> 17;
        s ^= s << 5;
        let payload: Vec<u8> = (0..s % 1500).map(|i| (s >> (i % 24)) as u8).collect();
        let mut out = vec![0u8; 20 + payload.len()];
        let n = build(&request(&payload, (s >> 8) as u8), &mut out).ok().expect("fits");
        let (h, body) = parse(&out[..n]).ok().expect("the parser takes it");
        assert_eq!((h.src, h.dst, h.protocol, body), (SRC, DST, 6, &payload[..]));
    }
}

#[test]
fn a_datagram_too_large_or_a_buffer_too_small_is_refused() {
    let big = vec![0u8; 65535 - 20 + 1];
    let mut out = vec![0u8; 65536];
    assert!(matches!(build(&request(&big, 0), &mut out), Err(BuildError::PayloadTooLarge)));
    let most = vec![0u8; 65535 - 20];
    assert_eq!(build(&request(&most, 0), &mut out).ok(), Some(65535), "the largest there is");
    let mut short = [0u8; 22];
    assert!(matches!(build(&request(b"abc", 0), &mut short), Err(BuildError::OutputTooSmall)));
    assert_eq!(short, [0u8; 22], "nothing written to a buffer refused");
}
