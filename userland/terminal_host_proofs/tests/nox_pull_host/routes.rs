// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors

//! Which way a pull goes (nox/pull/route.rs): as it did on Direct, through
//! Tor on every other default, and nowhere when that network
//! is not running, never Direct in its place.

use crate::route::{name_of, way, Way, ANON_DOWN};

#[test]
fn direct_goes_direct_whatever_runs() {
    assert_eq!(way(true, 0), Ok(Way::Direct));
    assert_eq!(way(true, 4321), Ok(Way::Direct));
}

#[test]
fn off_direct_a_pull_goes_through_net_anon() {
    assert_eq!(way(false, 4321), Ok(Way::Anon(4321)));
}

#[test]
fn off_direct_with_net_anon_down_nothing_is_sent() {
    assert_eq!(way(false, 0), Err(ANON_DOWN));
}

#[test]
fn the_tunnel_is_opened_to_the_name_without_its_port() {
    assert_eq!(name_of(b"example.org:8080"), b"example.org");
    assert_eq!(name_of(b"example.org"), b"example.org");
    assert_eq!(name_of(b"abc.onion"), b"abc.onion");
}
