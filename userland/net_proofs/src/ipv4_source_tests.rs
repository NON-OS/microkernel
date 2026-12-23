// NONOS Operating System (AGPL-3.0-or-later)

//! The source addresses net.ip refuses on receive, against RFC 1122
//! 3.2.1.3: no host has a broadcast, multicast, reserved, unspecified or
//! loopback address, and none but this one has its own. Two addresses
//! share a subnet when they agree on the bits its prefix names.

use crate::ipv4::addr::{same_subnet, source_ok};

const SRC: [u8; 4] = [10, 0, 2, 2];
const DST: [u8; 4] = [10, 0, 2, 15];

#[test]
fn a_source_no_host_can_have_is_refused() {
    for src in [
        [0, 0, 0, 0],
        [0, 1, 2, 3],
        [127, 0, 0, 1],
        [224, 0, 0, 1],
        [240, 0, 0, 1],
        [255, 255, 255, 255],
        DST,
    ] {
        assert!(!source_ok(&src, &DST), "{src:?}");
    }
    for src in [SRC, [1, 1, 1, 1], [223, 255, 255, 254]] {
        assert!(source_ok(&src, &DST), "{src:?}");
    }
}

#[test]
fn a_subnet_holds_the_addresses_its_prefix_names() {
    let (a, b, c) = ([10, 0, 0, 1], [10, 0, 0, 200], [10, 0, 1, 1]);
    assert!(same_subnet(&a, &b, 24) && !same_subnet(&a, &c, 24), "a /24");
    assert!(same_subnet(&a, &c, 0), "a /0 holds every address");
    assert!(!same_subnet(&a, &b, 33) && same_subnet(&a, &a, 40), "past 32 is 32");
}
