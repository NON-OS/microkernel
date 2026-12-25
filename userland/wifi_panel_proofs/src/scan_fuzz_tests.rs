// NONOS Operating System (AGPL-3.0-or-later)
//! The scan reply as Settings reads it (nonos_wifi_client/src/wire.rs),
//! fed octets cut short, grown past their end, with counts and lengths at
//! their extremes and entries repeated, from `corpus/scan_reply`. It reads
//! what is whole and stops at the first entry that is not: no panic, no
//! more networks than the count says or the octets hold, no SSID over 32.

use crate::fuzz_mut::{each, inputs, unhex};
use crate::wifi::parse_scan;

const REPLIES: [&str; 3] = [
    include_str!("../corpus/scan_reply/three.hex"),
    include_str!("../corpus/scan_reply/longest.hex"),
    include_str!("../corpus/scan_reply/empty.hex"),
];

#[test]
fn replies_cut_grown_and_repeated_are_read_or_refused() {
    each(&inputs(&REPLIES, 0x5eed_5ca7, 6_000), |buf| {
        let mut nets = Vec::new();
        let n = parse_scan(buf, |net| nets.push(net));
        assert_eq!(n, nets.len());
        assert!(n <= usize::from(buf.first().copied().unwrap_or(0)));
        // Each network takes three octets and its SSID after the count.
        let used: usize = nets.iter().map(|m| 3 + m.ssid().len()).sum();
        assert!(1 + used <= buf.len().max(1));
        assert!(nets.iter().all(|m| m.ssid().len() <= 32));
    });
}

#[test]
fn a_count_past_the_octets_reads_only_what_is_there() {
    let mut buf = unhex(REPLIES[0]);
    buf[0] = 0xff;
    assert_eq!(parse_scan(&buf, |_| {}), 3);
    let mut many = vec![0xff];
    (0..300).for_each(|_| many.extend_from_slice(&[50, 1, 1, b'x']));
    assert_eq!(parse_scan(&many, |_| {}), 255, "no more than the count says");
}
