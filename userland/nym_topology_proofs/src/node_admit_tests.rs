// NONOS Operating System (AGPL-3.0-or-later)
//! A fetched directory node carries a public unicast address and ports in
//! range, or is dropped (NKA-2026-155): a gateway is dialled before any key
//! is used, and a port above 65535 wrapped with a cast.

use crate::directory_sync::api::node::parse_node;
use crate::directory_sync::api::node_admit::{port, public_unicast};
use crate::topology::Role;

const GATEWAY: &str = r#"{"node_id":7,
    "ed25519_identity_pubkey":"D5LHPRKqP8Kavy4CZYrN6uuBsM1fXCNSkRkuYsdpwB7A",
    "ip_addresses":["51.68.220.113"],"mix_port":1789,"entry":{"ws_port":9000},
    "x25519_sphinx_pubkey":"BraYW1mMtKS5ux7TVekaxsoZo5KeyGdyy3bzXbKLySzF"}"#;

const MIX: &str = r#"{"node_id":335,
    "ed25519_identity_pubkey":"D5LHPRKqP8Kavy4CZYrN6uuBsM1fXCNSkRkuYsdpwB7A",
    "ip_addresses":["51.68.220.113"],"mix_port":1789,
    "x25519_sphinx_pubkey":"BraYW1mMtKS5ux7TVekaxsoZo5KeyGdyy3bzXbKLySzF",
    "role":{"Mixnode":{"layer":3}}}"#;

#[test]
fn every_non_public_first_octet_range_is_refused() {
    // Every address, by its first three octets: the ranges are exact.
    for a in 0..=255u8 {
        for b in 0..=255u8 {
            for c in [0u8, 2, 100, 113, 255] {
                let private = a == 0
                    || a == 10
                    || (a == 100 && (64..=127).contains(&b))
                    || a == 127
                    || (a == 169 && b == 254)
                    || (a == 172 && (16..=31).contains(&b))
                    || (a == 192 && b == 0 && (c == 0 || c == 2))
                    || (a == 192 && b == 168)
                    || (a == 198 && (18..=19).contains(&b))
                    || (a == 198 && b == 51 && c == 100)
                    || (a == 203 && b == 0 && c == 113)
                    || a >= 224;
                assert_eq!(public_unicast([a, b, c, 1]), !private, "{a}.{b}.{c}.1");
            }
        }
    }
}

#[test]
fn a_port_is_one_to_65535() {
    assert_eq!(port(0), None);
    assert_eq!(port(1), Some(1));
    assert_eq!(port(65535), Some(65535));
    assert_eq!(port(65536), None, "wrapped to 0 with the cast");
    assert_eq!(port(65536 + 9000), None, "wrapped to 9000 with the cast");
    assert_eq!(port(u64::MAX), None);
}

#[test]
fn the_reader_drops_a_node_it_would_dial_inside_the_machine() {
    assert!(parse_node(GATEWAY.as_bytes(), Role::EntryGateway).is_some(), "a public gateway");
    for ip in ["127.0.0.1", "10.0.2.2", "192.168.1.1", "169.254.169.254", "100.64.0.1", "224.0.0.1"] {
        let bad = GATEWAY.replace("51.68.220.113", ip);
        assert!(parse_node(bad.as_bytes(), Role::EntryGateway).is_none(), "{ip}");
    }
    let wrapped = GATEWAY.replace(r#""ws_port":9000"#, r#""ws_port":74536"#);
    assert!(parse_node(wrapped.as_bytes(), Role::EntryGateway).is_none(), "ws_port 74536");
    let wrapped = MIX.replace(r#""mix_port":1789"#, r#""mix_port":67325"#);
    assert!(parse_node(wrapped.as_bytes(), Role::Mix).is_none(), "mix_port 67325");
    let wrapped = MIX.replace(r#""layer":3"#, r#""layer":259"#);
    assert!(parse_node(wrapped.as_bytes(), Role::Mix).is_none(), "layer 259 wrapped to 3");
}
