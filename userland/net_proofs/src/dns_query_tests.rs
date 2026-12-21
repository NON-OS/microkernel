// NONOS Operating System (AGPL-3.0-or-later)

//! The query net.dns sends, through the tunnel only, against RFC 1035 4.1:
//! a header that asks for recursion and holds one question, the name as
//! length-prefixed labels ending in the root, QTYPE A or AAAA and QCLASS IN,
//! and the limits of 63 octets a label and 255 a name.

use crate::dns::{build_a_query, build_aaaa_query, read_name};

fn query(name: &str) -> Option<Vec<u8>> {
    let mut out = [0u8; 512];
    build_a_query(0xbeef, name, &mut out).ok().map(|n| out[..n].to_vec())
}

#[test]
fn the_header_asks_for_recursion_with_one_question() {
    let q = query("example.com").expect("builds");
    assert_eq!(&q[0..2], &[0xbe, 0xef], "the id");
    assert_eq!(&q[2..4], &[0x01, 0x00], "RD set, QR, opcode, AA, TC, RA and RCODE clear");
    assert_eq!(&q[4..12], &[0, 1, 0, 0, 0, 0, 0, 0], "QDCOUNT 1, no other section");
}

#[test]
fn the_question_is_labels_then_qtype_and_qclass() {
    let q = query("example.com").expect("builds");
    assert_eq!(&q[12..25], b"\x07example\x03com\x00");
    assert_eq!(&q[25..29], &[0, 1, 0, 1], "QTYPE A, QCLASS IN");
    let mut out = [0u8; 64];
    let n = build_aaaa_query(1, "example.com", &mut out).ok().expect("builds");
    assert_eq!(&out[n - 4..n], &[0, 28, 0, 1], "QTYPE AAAA");
}

#[test]
fn a_trailing_dot_names_the_same_name() {
    assert_eq!(query("example.com."), query("example.com"));
}

#[test]
fn a_label_of_64_octets_or_an_empty_label_is_refused() {
    let label = "a".repeat(63);
    assert!(query(&format!("{label}.com")).is_some(), "63 is the most");
    assert!(query(&format!("a{label}.com")).is_none(), "64");
    for name in ["a..com", ".com", "a.com.."] {
        assert!(query(name).is_none(), "{name}");
    }
}

#[test]
fn a_name_past_255_octets_on_the_wire_is_refused() {
    // Four labels of 62 and one of 3: 4 * 63 + 4 + the root is 257 octets;
    // one of 1 makes 255.
    let long = |last: usize| format!("{0}.{0}.{0}.{0}.{1}", "b".repeat(62), "c".repeat(last));
    assert!(query(&long(1)).is_some(), "255 octets");
    assert!(query(&long(3)).is_none(), "257 octets");
}

#[test]
fn a_buffer_too_small_is_refused() {
    for len in [0usize, 11, 12, 20, 28] {
        let mut out = vec![0u8; len];
        assert!(build_a_query(1, "example.com", &mut out).is_err(), "{len} bytes");
    }
    let mut out = [0u8; 29];
    assert_eq!(build_a_query(1, "example.com", &mut out).ok(), Some(29), "exactly enough");
}

#[test]
fn the_name_reads_back_through_the_capsule_reader() {
    for name in ["example.com", "a.b.c.d.e", "xn--nxasmq6b.example"] {
        let q = query(name).expect("builds");
        let (read, end) = read_name(&q, 12).ok().expect("reads");
        assert_eq!(end, q.len() - 4, "{name}: the question follows the name");
        assert!(q[12..end].starts_with(read.wire()), "{name}");
    }
}
