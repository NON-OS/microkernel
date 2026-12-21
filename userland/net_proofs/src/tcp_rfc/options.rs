// NONOS Operating System (AGPL-3.0-or-later)

//! The option walk net.tcp reads a peer segment with, against RFC 9293 3.1
//! and RFC 7323 2.3: end-of-list stops it, no-operation is one byte, any
//! other option is stepped over by its length, a malformed MSS or window
//! scale is not taken, a shift above 14 is taken as 14, and no length a peer
//! writes reads outside the options area.

use crate::tcp::options::{peer_mss, peer_wscale, WSCALE_MAX};

#[test]
fn the_mss_and_window_scale_are_read_past_nops_and_unknown_options() {
    let opts = [1, 1, 8, 10, 0, 0, 0, 1, 0, 0, 0, 2, 2, 4, 0x05, 0xb4, 3, 3, 7, 1];
    assert_eq!((peer_mss(&opts), peer_wscale(&opts)), (Some(1460), Some(7)));
}

#[test]
fn end_of_list_ends_the_walk() {
    let opts = [0, 2, 4, 0x05, 0xb4, 3, 3, 7];
    assert_eq!((peer_mss(&opts), peer_wscale(&opts)), (None, None));
}

#[test]
fn an_option_of_the_wrong_length_is_not_taken() {
    assert_eq!(peer_mss(&[2, 3, 0x05]), None, "an MSS of one byte");
    assert_eq!(peer_mss(&[2, 6, 0x05, 0xb4, 0, 0]), None, "an MSS of four bytes");
    assert_eq!(peer_wscale(&[3, 4, 7, 0]), None, "a window scale of two bytes");
}

#[test]
fn a_shift_above_fourteen_is_taken_as_fourteen() {
    assert_eq!(WSCALE_MAX, 14);
    for shift in [14u8, 15, 200, 255] {
        assert_eq!(peer_wscale(&[3, 3, shift]), Some(14), "{shift}");
    }
    assert_eq!(peer_wscale(&[3, 3, 0]), Some(0));
}

#[test]
fn a_length_under_two_or_past_the_area_ends_the_walk_in_bounds() {
    assert_eq!(peer_mss(&[8, 0, 2, 4, 0x05, 0xb4]), None, "length 0");
    assert_eq!(peer_mss(&[8, 1, 2, 4, 0x05, 0xb4]), None, "length 1");
    assert_eq!(peer_mss(&[2, 4, 0x05]), None, "an MSS cut short");
    assert_eq!(peer_mss(&[8, 40, 2, 4, 0x05, 0xb4]), None, "a length past the area");
    assert_eq!(peer_mss(&[2]), None, "a kind with no length");
    assert_eq!(peer_mss(&[]), None);
}

#[test]
fn any_options_area_is_walked_without_a_panic() {
    let mut s = 0x7323_0001u32;
    for _ in 0..200_000 {
        s ^= s << 13;
        s ^= s >> 17;
        s ^= s << 5;
        let area: Vec<u8> = (0..s % 41).map(|i| (s.rotate_left(i) % 6) as u8).collect();
        let _ = peer_mss(&area);
        assert!(peer_wscale(&area).is_none_or(|w| w <= WSCALE_MAX));
    }
}
