// NONOS Operating System (AGPL-3.0-or-later)
//! SOCKS5 as std speaks it through a proxy: the CONNECT carries the name,
//! and a reply from another process is read only once it is whole.

use crate::tunnel_socks::{
    connect_reply, connect_request, method_reply, Parsed, CONNECT_MAX, GREETING, REP_OK,
};

#[test]
fn the_greeting_offers_no_authentication() {
    assert_eq!(GREETING, [5, 1, 0]);
}

#[test]
fn a_connect_names_the_host_and_never_an_address() {
    let mut out = [0u8; CONNECT_MAX];
    let n = connect_request(b"example.org", 443, &mut out).expect("fits");
    assert_eq!(&out[..n], b"\x05\x01\x00\x03\x0bexample.org\x01\xbb");
    let long = [b'a'; 255];
    assert_eq!(connect_request(&long, 1, &mut out), Some(CONNECT_MAX));
}

#[test]
fn a_name_socks_cannot_carry_is_refused() {
    let mut out = [0u8; CONNECT_MAX];
    assert_eq!(connect_request(b"", 80, &mut out), None);
    assert_eq!(connect_request(&[b'a'; 256], 80, &mut out), None);
}

#[test]
fn the_method_reply_waits_for_two_bytes() {
    assert_eq!(method_reply(&[]), Parsed::Need);
    assert_eq!(method_reply(&[5]), Parsed::Need);
    assert_eq!(method_reply(&[5, 0, 9]), Parsed::Done(true, 2));
    assert_eq!(method_reply(&[5, 0xff]), Parsed::Done(false, 2));
    assert_eq!(method_reply(&[4, 0]), Parsed::Bad);
}

#[test]
fn the_connect_reply_is_read_only_when_whole() {
    let v4 = [5, REP_OK, 0, 1, 10, 0, 0, 1, 0, 80];
    for cut in 0..v4.len() {
        assert_eq!(connect_reply(&v4[..cut]), Parsed::Need, "cut {cut}");
    }
    assert_eq!(connect_reply(&v4), Parsed::Done(REP_OK, 10));
    let mut v6 = [0u8; 22];
    v6[..4].copy_from_slice(&[5, 4, 0, 4]);
    assert_eq!(connect_reply(&v6), Parsed::Done(4, 22));
    assert_eq!(connect_reply(&[5, 0, 0, 3]), Parsed::Need);
    assert_eq!(connect_reply(&[5, 0, 0, 3, 1, b'x', 0, 1]), Parsed::Done(0, 8));
    assert_eq!(connect_reply(&[4, 0, 0, 1]), Parsed::Bad);
    assert_eq!(connect_reply(&[5, 0, 0, 9]), Parsed::Bad);
}
