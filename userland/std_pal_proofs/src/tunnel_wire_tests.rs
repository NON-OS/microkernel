// NONOS Operating System (AGPL-3.0-or-later)
//! The frames std sends a proxy are the ones both proxies parse: the markers
//! and layout net.anon reads (server/socks/frame.rs), byte for byte.

use crate::tunnel_wire::{head, next_seq, reset, FIRST_NAMED, HEAD, NUMBERED_ON, RESET_ON};

const ANON: &str = include_str!("../../capsule_net_anon/src/server/socks/frame.rs");

#[test]
fn the_markers_are_the_ones_net_anon_reads() {
    assert!(ANON.contains(&format!("const STREAM_RESET_ON: u8 = {RESET_ON};")));
    assert!(ANON.contains(&format!("const STREAM_NUMBERED_ON: u8 = {NUMBERED_ON};")));
    assert!(ANON.contains("0 => None,"), "a frame naming stream 0 is refused");
    assert_eq!(FIRST_NAMED, 1);
}

#[test]
fn a_reset_names_its_stream_little_endian() {
    assert_eq!(reset(7), [RESET_ON, 7, 0, 0, 0]);
    assert_eq!(reset(0x0403_0201), [RESET_ON, 1, 2, 3, 4]);
}

#[test]
fn a_head_is_marker_stream_then_number() {
    let h = head(2, 0x0403_0201);
    assert_eq!(h.len(), HEAD);
    assert_eq!(h, [NUMBERED_ON, 2, 0, 0, 0, 1, 2, 3, 4]);
}

#[test]
fn the_number_never_reaches_zero() {
    assert_eq!(next_seq(1), 2);
    assert_eq!(next_seq(u32::MAX), 1);
    assert_eq!(next_seq(0), 1);
}
