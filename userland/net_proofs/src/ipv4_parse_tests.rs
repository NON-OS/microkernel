// NONOS Operating System (AGPL-3.0-or-later)

//! The IPv4 header parser of net.ip against the receive rules of RFC 791 and
//! RFC 1122 3.2.1: the version, the header length, the total length, the
//! header checksum, fragments, and padding below the total length. Each
//! datagram is built here and sealed with the capsule checksum, so a refusal
//! is the rule under test and not a bad checksum by accident.

use crate::ipv4::checksum::seal_at;
use crate::ipv4::parse::{parse, ParseError};

const SRC: [u8; 4] = [10, 0, 2, 2];
const DST: [u8; 4] = [10, 0, 2, 15];

/// A datagram of `ihl` header words carrying `payload`, with the given
/// flags and fragment offset word, the total length it states, and the
/// header sealed last.
fn datagram(ihl: u8, frag: u16, payload: &[u8], stated: Option<u16>) -> Vec<u8> {
    let hlen = usize::from(ihl) * 4;
    let mut p = vec![0u8; hlen.max(20)];
    p[0] = 0x40 | ihl;
    let total = stated.unwrap_or((hlen + payload.len()) as u16);
    p[2..4].copy_from_slice(&total.to_be_bytes());
    p[6..8].copy_from_slice(&frag.to_be_bytes());
    p[8] = 64;
    p[9] = 17;
    p[12..16].copy_from_slice(&SRC);
    p[16..20].copy_from_slice(&DST);
    for (i, b) in p.iter_mut().enumerate().skip(20) {
        *b = 0x01 + i as u8;
    }
    seal_at(&mut p[..hlen.max(20)], 10);
    p.extend_from_slice(payload);
    p
}

#[test]
fn a_plain_datagram_gives_its_fields_and_payload() {
    let p = datagram(5, 0, b"hello", None);
    let (h, payload) = parse(&p).ok().expect("parses");
    assert_eq!((h.protocol, h.src, h.dst, payload), (17, SRC, DST, &b"hello"[..]));
}

#[test]
fn options_are_skipped_and_covered_by_the_checksum() {
    let p = datagram(15, 0, b"x", None);
    assert_eq!(parse(&p).ok().map(|(_, b)| b), Some(&b"x"[..]));
    let mut bad = p.clone();
    bad[59] ^= 1;
    assert!(matches!(parse(&bad), Err(ParseError::BadChecksum)));
}

#[test]
fn padding_past_the_total_length_is_not_payload() {
    let mut p = datagram(5, 0, b"abc", None);
    p.extend_from_slice(&[0; 23]); // an Ethernet minimum frame pads like this
    assert_eq!(parse(&p).ok().map(|(_, b)| b), Some(&b"abc"[..]));
}

#[test]
fn every_version_but_four_is_refused() {
    for v in (0u8..16).filter(|v| *v != 4) {
        let mut p = datagram(5, 0, b"", None);
        p[0] = (v << 4) | 5;
        assert!(matches!(parse(&p), Err(ParseError::BadVersion)), "version {v}");
    }
}

#[test]
fn a_header_length_below_five_words_or_past_the_buffer_is_refused() {
    for ihl in 0u8..5 {
        let mut p = datagram(5, 0, b"", None);
        p[0] = 0x40 | ihl;
        assert!(matches!(parse(&p), Err(ParseError::BadIhl)), "ihl {ihl}");
    }
    let p = datagram(15, 0, b"", None);
    assert!(matches!(parse(&p[..40]), Err(ParseError::BadIhl)));
    assert!(matches!(parse(&p[..56]), Err(ParseError::BadIhl)), "one word short");
}

#[test]
fn a_total_length_inside_the_header_or_past_the_data_is_refused() {
    for stated in [0u16, 19, 26] {
        let p = datagram(5, 0, b"abcde", Some(stated));
        assert!(matches!(parse(&p), Err(ParseError::TotalLengthMismatch)), "{stated}");
    }
}

#[test]
fn any_one_bit_changed_in_the_header_is_refused() {
    let p = datagram(5, 0, b"data", None);
    for bit in 0..160 {
        let mut q = p.clone();
        q[bit / 8] ^= 1 << (bit % 8);
        assert!(parse(&q).is_err(), "bit {bit}");
    }
}

#[test]
fn fragments_are_refused_and_dont_fragment_alone_is_not_one() {
    for frag in [0x2000u16, 0x0001, 0x1FFF, 0x2001, 0x6000] {
        let p = datagram(5, frag, b"", None);
        assert!(matches!(parse(&p), Err(ParseError::Fragmented)), "{frag:#x}");
    }
    assert!(parse(&datagram(5, 0x4000, b"", None)).is_ok());
}

#[test]
fn every_cut_short_header_is_refused_without_a_panic() {
    let p = datagram(5, 0, b"payload", None);
    for len in 0..20 {
        assert!(matches!(parse(&p[..len]), Err(ParseError::TooShort)), "{len}");
    }
}
