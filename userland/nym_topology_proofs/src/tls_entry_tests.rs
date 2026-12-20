// NONOS Operating System (AGPL-3.0-or-later)

//! A directory gateway record names a TLS entry only with a host name a
//! certificate can carry and a port in range, read from its own `entry`
//! object; anything else leaves it with none, so it is not dialled over TLS.

use crate::directory_sync::api::node::parse_node;
use crate::directory_sync::api::tls_entry::{dns_name, tls_entry};
use crate::topology::{Role, TLS_HOST_MAX};

/// The shape the live entry-gateway list sends (2026-12-20).
const GATEWAY: &str = r#"{"node_id":7,
    "ed25519_identity_pubkey":"D5LHPRKqP8Kavy4CZYrN6uuBsM1fXCNSkRkuYsdpwB7A",
    "ip_addresses":["51.68.220.113"],"mix_port":1789,
    "entry":{"hostname":"nym-exit-at01.example.net","ws_port":9000,"wss_port":9001},
    "x25519_sphinx_pubkey":"BraYW1mMtKS5ux7TVekaxsoZo5KeyGdyy3bzXbKLySzF"}"#;

fn with_entry(entry: &str) -> String {
    GATEWAY.replace(
        r#"{"hostname":"nym-exit-at01.example.net","ws_port":9000,"wss_port":9001}"#,
        entry,
    )
}

#[test]
fn a_gateway_with_a_name_and_a_tls_port_has_an_entry() {
    let node = parse_node(GATEWAY.as_bytes(), Role::EntryGateway).expect("parses");
    let tls = node.tls.expect("a TLS entry");
    assert_eq!((tls.host(), tls.port), (&b"nym-exit-at01.example.net"[..], 9001));
}

#[test]
fn no_name_no_port_or_null_leaves_no_entry() {
    for entry in [
        r#"{"ws_port":9000,"wss_port":9001}"#,
        r#"{"hostname":"gw.example.net","ws_port":9000}"#,
        r#"{"hostname":"gw.example.net","ws_port":9000,"wss_port":null}"#,
        r#"{"hostname":null,"ws_port":9000,"wss_port":9001}"#,
        r#"{"hostname":"gw.example.net","wss_port":0}"#,
        r#"{"hostname":"gw.example.net","wss_port":65536}"#,
        "null",
    ] {
        let rec = with_entry(entry);
        assert!(tls_entry(rec.as_bytes()).is_none(), "{entry}");
        assert!(parse_node(rec.as_bytes(), Role::EntryGateway).is_some(), "{entry}: still a node");
    }
}

#[test]
fn a_name_or_port_outside_the_entry_object_is_not_read_as_its_own() {
    // A later sibling object sits at the same depth as the keys of `entry`.
    let rec =
        with_entry(r#"{"hostname":"gw.example.net","ws_port":9000},"other":{"wss_port":9001}"#);
    assert!(tls_entry(rec.as_bytes()).is_none());
}

#[test]
fn a_mix_names_no_tls_entry_even_when_sent_one() {
    let mix = GATEWAY.replace(r#""node_id":7,"#, r#""node_id":7,"role":{"Mixnode":{"layer":2}},"#);
    let node = parse_node(mix.as_bytes(), Role::Mix).expect("parses");
    assert!(node.tls.is_none());
}

#[test]
fn only_a_name_a_certificate_can_carry_is_kept() {
    for good in ["a.b", "nym-exit-at01.hermes-stakepool.de", "node.darthfruits.ai", "x1.y2z"] {
        assert!(dns_name(good.as_bytes()), "{good}");
    }
    let long_label = format!("{}.net", "a".repeat(64));
    let too_long = format!("{}.net", "a.".repeat(TLS_HOST_MAX / 2));
    for bad in [
        "",
        "localhost",
        "152.53.92.255",
        "gw.example.net.",
        ".gw.net",
        "gw..net",
        "-gw.net",
        "gw-.net",
        "gw.example.1",
        "gw_x.net",
        "gw.net:443",
        "gw.net/x",
        "gw\n.net",
        "g w.net",
        long_label.as_str(),
        too_long.as_str(),
    ] {
        assert!(!dns_name(bad.as_bytes()), "{bad:?}");
    }
}

#[test]
fn a_record_never_panics_however_it_is_cut() {
    let rec = GATEWAY.as_bytes();
    for end in 0..rec.len() {
        let _ = tls_entry(&rec[..end]);
        let _ = parse_node(&rec[..end], Role::EntryGateway);
    }
}
