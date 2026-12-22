// NONOS Operating System (AGPL-3.0-or-later)

//! The DHCP reply parser of net.dhcp against the option rules of RFC 2131
//! and RFC 2132: the magic cookie, PAD and END, an option of the wrong
//! length, and the router list in order of preference. A reply that breaks
//! one of them must not leave a value the client then installs.

use crate::dhcp::constants::{HEADER_LEN, MAGIC_COOKIE};
use crate::dhcp::parse;

extern crate alloc;
use alloc::vec::Vec;

/// A BOOTREPLY with no options, then `options` as written on the wire.
fn reply(options: &[u8]) -> Vec<u8> {
    let mut m = alloc::vec![0u8; HEADER_LEN];
    (m[0], m[1], m[2]) = (2, 1, 6);
    m[16..20].copy_from_slice(&[10, 0, 2, 15]);
    m[236..240].copy_from_slice(&MAGIC_COOKIE);
    m.extend_from_slice(options);
    m
}

#[test]
fn a_cookie_other_than_rfc_1497_is_refused() {
    for at in 236..240 {
        let mut m = reply(&[53, 1, 2, 255]);
        m[at] ^= 0x01;
        assert!(parse(&m).is_err(), "cookie byte {at}");
    }
}

#[test]
fn pad_is_skipped_and_nothing_after_end_is_read() {
    let m =
        reply(&[0, 0, 53, 1, 2, 0, 3, 4, 10, 0, 2, 2, 255, 6, 4, 9, 9, 9, 9, 51, 4, 0, 0, 0, 1]);
    let Ok(msg) = parse(&m) else { panic!("parses") };
    assert_eq!((msg.message_type, msg.router), (2, [10, 0, 2, 2]));
    assert_eq!((msg.dns, msg.lease_seconds), ([0; 4], 0), "past END is not the reply");
}

#[test]
fn a_fixed_length_option_of_another_length_is_not_read() {
    let m = reply(&[53, 2, 5, 5, 1, 3, 255, 255, 255, 51, 2, 0, 9, 54, 5, 10, 0, 2, 2, 7, 255]);
    let Ok(msg) = parse(&m) else { panic!("parses") };
    assert_eq!(msg.message_type, 0);
    assert_eq!(msg.subnet_mask, [0; 4]);
    assert_eq!(msg.lease_seconds, 0);
    assert_eq!(msg.server_id, [0; 4]);
}

#[test]
fn a_fixed_length_option_longer_than_its_length_is_not_read() {
    let m = reply(&[1, 5, 255, 255, 255, 0, 9, 51, 8, 0, 0, 1, 0, 0, 0, 0, 0, 255]);
    let Ok(msg) = parse(&m) else { panic!("parses") };
    assert_eq!((msg.subnet_mask, msg.lease_seconds), ([0; 4], 0));
}

#[test]
fn of_several_routers_the_first_is_kept() {
    let m = reply(&[3, 8, 10, 0, 2, 2, 10, 0, 2, 3, 255]);
    let Ok(msg) = parse(&m) else { panic!("parses") };
    assert_eq!(msg.router, [10, 0, 2, 2], "RFC 2132 3.5 lists routers by preference");
}

#[test]
fn a_router_or_dns_shorter_than_one_address_is_not_read() {
    let m = reply(&[3, 3, 10, 0, 2, 6, 2, 9, 9, 255]);
    let Ok(msg) = parse(&m) else { panic!("parses") };
    assert_eq!((msg.router, msg.dns), ([0; 4], [0; 4]));
}

#[test]
fn an_option_with_no_length_byte_or_cut_short_is_refused() {
    for options in [&[53][..], &[53, 1][..], &[51, 4, 0, 0, 0][..], &[3, 255, 1][..]] {
        assert!(parse(&reply(options)).is_err(), "{options:?}");
    }
}
