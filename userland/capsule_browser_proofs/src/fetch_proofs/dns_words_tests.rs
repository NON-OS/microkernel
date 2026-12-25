// NONOS Operating System (AGPL-3.0-or-later)
#![cfg(test)]
//! Each way a name lookup fails is said in plain words in the browser, as
//! what happened: no answer, a name that does not exist, a server that
//! refused it, an answer that failed its check, and no lookup running.
//! The name is asked of net.dns once and of nothing else: it is never
//! handed to another resolver or to net.sockets to look up over again, in
//! the clear or otherwise, and a page on Tor or the mixnet asks no
//! resolver at all. None is tried again at once.

use super::fetch_fixtures::url_of;
use super::fetch_wire::FakeWire;
use crate::browser::fetch::open::open;
use crate::browser::fetch::retryable_error::retry_nav;
use crate::browser::fetch::run::run;
use crate::browser::fetch::wire::Resolved;
use crate::browser::fetch::words::words;
use crate::browser::net::mixnet::Way;

const HOST: &str = "shop.example";

/// The code a load of HOST ends with when the lookup answers `found`, and
/// what the wire was asked.
fn ends(found: Resolved, mixnet: bool) -> (Option<&'static str>, u32, usize) {
    let mut w = FakeWire::at(0);
    w.resolver = Some(found);
    w.mixnet = mixnet;
    w.tor = mixnet;
    let mut f = open(&mut w, url_of(&format!("http://{HOST}/")), None).expect("open");
    run(&mut w, &mut f, 30);
    run(&mut w, &mut f, 30);
    (f.error, w.resolves, w.connects.len())
}

#[test]
fn each_failure_is_said_as_itself_after_one_ask_of_net_dns() {
    let cases = [
        (Resolved::NoDns, "dns unreachable", "no DNS server is reachable"),
        (Resolved::Unknown, "dns failed", "No address was found"),
        (Resolved::Refused, "dns refused", "refused or failed the request"),
        (Resolved::BadAnswer, "dns bad answer", "an answer that failed its check"),
        (Resolved::Unavailable, "dns not running", "Name lookup is not running"),
        (Resolved::NoResolver, "dns no resolver", "has not named a DNS server"),
    ];
    for (found, code, plain) in cases {
        let (error, resolves, connects) = ends(found, false);
        assert_eq!(error, Some(code), "{found:?}");
        assert_eq!((resolves, connects), (1, 0), "{found:?}: asked once, and nothing else");
        assert!(!retry_nav(code, false), "{code}: not tried again at once");
        let said = words(code, Way::Direct, HOST);
        assert!(said.contains(plain) && said.contains(HOST), "{code}: {said}");
        assert!(said.ends_with('.') && !said.contains("dns "), "{code}: a sentence: {said}");
        if found != Resolved::Unknown {
            assert!(!said.contains("spelling"), "{code}: not a misspelling: {said}");
        }
    }
}

#[test]
fn a_page_on_tor_asks_no_resolver_whatever_one_would_say() {
    for found in [Resolved::NoDns, Resolved::Unavailable, Resolved::BadAnswer] {
        let (error, resolves, connects) = ends(found, true);
        assert_eq!((error, resolves, connects), (None, 0, 0), "{found:?}: the name goes to Tor");
    }
}

/* What net.dns says, as resolve.rs reads it: its own deadline ends before
 * the browser's, so a server that never answered is said as that; a reply
 * that is not one, or an answer net.dns could not read, failed its check;
 * and nothing is asked of net.sockets. */
#[test]
fn net_dns_is_read_as_it_answers_and_is_the_only_resolver() {
    let resolve = include_str!("../../../capsule_browser/src/browser/net/resolve.rs");
    let dns = include_str!("../../../capsule_net_dns/src/server/handlers/resolve_common.rs");
    let errno = include_str!("../../../capsule_net_dns/src/protocol/errno.rs");
    assert!(dns.contains("const DEADLINE_MS: i64 = 3000;"));
    assert!(resolve.contains("const RESOLVE_MS: u64 = 4000;"), "longer than net.dns's 3 s");
    assert!(errno.contains("pub const E_BAD_ANSWER: u16 = 13;"));
    assert!(resolve.contains("const BAD_ANSWER: u16 = 13;"));
    assert!(errno.contains("pub const E_NO_RESOLVER: u16 = 14;"));
    assert!(resolve.contains("const NO_RESOLVER: u16 = 14;"));
    assert!(resolve.contains("Err(Fault::Status(NO_RESOLVER)) => Resolved::NoResolver,"));
    assert!(resolve.contains(
        "Err(Fault::Status(BAD_ANSWER) | Fault::Garbled) | Ok(_) => Resolved::BadAnswer,"
    ));
    assert!(resolve.contains("Err(Fault::Lost) => Resolved::NoDns,"));
    assert!(resolve
        .contains("if !super::mixnet::direct_allowed() {\n        return Resolved::Unavailable;"));
    let connect = include_str!("../../../capsule_browser/src/browser/fetch/connect.rs");
    assert!(!connect.contains("connect_host"), "no lookup handed to net.sockets");
    let reply = include_str!("../../../capsule_net_dns/src/server/handlers/resolve_reply.rs");
    assert!(reply.contains("first_address(payload).map_err(|_| E_BAD_ANSWER)?;"));
}
