// NONOS Operating System (AGPL-3.0-or-later)

//! The Roughtime message reader, the TCP framing and the request, against
//! sections 4, 5 and 5.1 of RFC 10049: a header is read
//! only when its count, offsets and tag order all hold, a packet only when
//! its magic and length do, and the request is what section 5.1 lays out.

use crate::roughtime::message::{Message, MessageError, MAX_PAIRS};
use crate::roughtime::packet::{frame, unframe, PacketError, MAX_MESSAGE};
use crate::roughtime::request::{build, srv, REQUEST_LEN};
use crate::roughtime::tag::*;
use crate::roughtime_server::{h, message};

fn words(w: &[u32]) -> Vec<u8> {
    w.iter().flat_map(|v| v.to_le_bytes()).collect()
}

#[test]
fn a_message_gives_each_value_by_its_tag() {
    let m = message(&[(NONC, vec![1; 32]), (TYPE, words(&[1])), (PATH, vec![])]);
    let m = Message::parse(&m).expect("parses");
    assert_eq!(m.get(NONC), Some(&[1u8; 32][..]));
    assert_eq!(m.get(TYPE), Some(&words(&[1])[..]));
    assert_eq!(m.get(PATH), Some(&[][..]), "a value may be empty");
    assert_eq!(m.get(SREP), None);
}

#[test]
fn a_header_that_does_not_hold_is_refused() {
    let short_values = [words(&[2, 8]), words(&[NONC, TYPE]), vec![0; 4]].concat();
    for (bytes, want) in [
        (words(&[0]), MessageError::Count),
        (words(&[MAX_PAIRS as u32 + 1]), MessageError::Count),
        (words(&[2, 4]), MessageError::Short),
        (vec![1, 0], MessageError::Short),
        (short_values, MessageError::Offset),
        ([words(&[2, 2]), words(&[NONC, TYPE]), vec![0; 8]].concat(), MessageError::Offset),
        ([words(&[2, 4]), words(&[TYPE, NONC]), vec![0; 8]].concat(), MessageError::Order),
        ([words(&[2, 4]), words(&[NONC, NONC]), vec![0; 8]].concat(), MessageError::Order),
        (
            [words(&[3, 8, 4]), words(&[VER, NONC, TYPE]), vec![0; 12]].concat(),
            MessageError::Offset,
        ),
    ] {
        assert_eq!(Message::parse(&bytes).err(), Some(want), "{bytes:?}");
    }
}

#[test]
fn random_bytes_never_panic_the_reader() {
    let mut s = 0x7031_u32;
    for _ in 0..100_000 {
        s ^= s << 13;
        s ^= s >> 17;
        s ^= s << 5;
        let len = (s % 96) as usize;
        let bytes: Vec<u8> = (0..len).map(|i| (s.rotate_left(i as u32) % 7) as u8).collect();
        if let Ok(m) = Message::parse(&bytes) {
            for t in [VER, NONC, TYPE, SREP] {
                let _ = m.get(t);
            }
        }
    }
}

#[test]
fn a_packet_is_read_whole_and_only_when_it_is_one() {
    let p = [frame(b"abcd"), frame(b"efgh")].concat();
    assert_eq!(unframe(&p), Ok(Some((&b"abcd"[..], 16))));
    assert_eq!(unframe(&p[16..]), Ok(Some((&b"efgh"[..], 16))));
    for end in 0..16 {
        assert_eq!(unframe(&p[..end]), Ok(None), "still arriving at {end}");
    }
    assert_eq!(unframe(b"ROUGHTIX"), Err(PacketError::Magic));
    assert_eq!(unframe(b"HTTP/1.1 400"), Err(PacketError::Magic));
    let long = [&b"ROUGHTIM"[..], &(MAX_MESSAGE as u32 + 1).to_le_bytes()].concat();
    assert_eq!(unframe(&long), Err(PacketError::TooLong));
}

#[test]
fn the_request_is_the_one_section_5_1_lays_out() {
    let key = [3u8; 32];
    let packet = build(&[9; 32], &key);
    let (msg, used) = unframe(&packet).expect("framed").expect("whole");
    assert_eq!((msg.len(), used), (REQUEST_LEN, packet.len()));
    let m = Message::parse(msg).expect("a message");
    assert_eq!(m.get(VER), Some(&words(&[1])[..]), "version 1 alone");
    assert_eq!(m.get(NONC), Some(&[9u8; 32][..]));
    assert_eq!(m.get(TYPE), Some(&words(&[0])[..]));
    assert_eq!(m.get(SRV), Some(&srv(&key)[..]));
    assert_eq!(srv(&key), h(0xff, &key, &[]), "H(0xff || key)");
    assert!(m.get(ZZZZ).is_some_and(|z| z.iter().all(|&b| b == 0)));
}
