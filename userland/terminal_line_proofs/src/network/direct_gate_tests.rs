// NONOS Operating System (AGPL-3.0-or-later)
//! `ping`, `nslookup` and `push`, which can only leave directly: each runs
//! only when Direct is the default network, and otherwise prints one line
//! saying why nothing was sent. The rule is nonos_route_link, so an
//! unreadable or unknown default refuses, as the mixnet it stands for.
//! `pull` goes through Tor off Direct (nox/pull/route.rs) and
//! says so in one line when that network is not running.

use crate::route_choice::choice;
use nonos_policy_proto::route::{DIRECT, NYM, TOR};

use crate::direct_gate::{refusal_line, NSLOOKUP, PING, PULL_OFF_DIRECT, PUSH};
use crate::direct_only::direct_refused;

fn every_default() -> impl Iterator<Item = Option<u8>> {
    core::iter::once(None).chain((0..=u8::MAX).map(Some))
}

#[test]
fn only_direct_lets_them_run() {
    for default in every_default() {
        for (command, what) in [(&b"ping"[..], PING), (b"nslookup", NSLOOKUP), (b"push", PUSH)] {
            let line = refusal_line(command, what, direct_refused(choice(default)));
            assert_eq!(
                line.is_none(),
                default == Some(DIRECT) && cfg!(feature = "direct-route"),
                "{default:?}"
            );
        }
    }
}

#[test]
fn a_refusal_names_the_command_the_network_and_what_was_not_sent() {
    let line = refusal_line(b"ping", PING, direct_refused(choice(Some(NYM)))).unwrap_or_default();
    assert_eq!(
        line,
        b"ping: the chosen network is the Nym mixnet, which is anonymous; \
          ICMP cannot cross it and would leave directly, so nothing was sent"
    );
    let line = refusal_line(b"nslookup", NSLOOKUP, direct_refused(choice(Some(TOR))));
    let line = line.unwrap_or_default();
    assert!(line.starts_with(b"nslookup: the chosen network is Tor"));
    assert!(line.ends_with(b"a lookup would leave in the clear, so nothing was sent"));
    let line = refusal_line(b"pull", PULL_OFF_DIRECT, Some("Tor is not running"));
    assert_eq!(
        line.unwrap_or_default(),
        b"pull: Tor is not running; a pull never falls back to Direct, \
          so nothing was sent"
    );
    let line = refusal_line(b"push", PUSH, direct_refused(choice(Some(NYM)))).unwrap_or_default();
    assert!(line.starts_with(b"push: the chosen network is the Nym mixnet"));
    assert!(line.ends_with(b", so nothing was sent"));
}

#[test]
fn every_refusal_is_one_line() {
    for default in every_default() {
        for what in [PING, NSLOOKUP, PULL_OFF_DIRECT, PUSH] {
            if let Some(line) = refusal_line(b"cmd", what, direct_refused(choice(default))) {
                assert!(!line.contains(&b'\n'));
                assert!(line.ends_with(b", so nothing was sent"));
            }
        }
    }
}
