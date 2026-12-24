// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.
//! What net.core's resolver never says: a .onion name to any server, and a
//! name to the serial log.

use super::never_asked::never_asked;

const RESOLVE_A: &str =
    include_str!("../../../capsule_net_core/src/server/handlers/dns/resolve_a.rs");

/*
 * A .onion name lives inside Tor alone. On Direct it was asked of the server
 * the lease named, in the clear, naming the hidden service to that server and
 * the path there.
 */
#[test]
fn a_onion_name_in_any_case_is_never_asked() {
    for name in [
        "duckduckgogg42xjoc72x3sjasowoarfbgcmvfimaftt6twagswzczad.onion",
        "a.b.ONION",
        "x.Onion.",
        "onion",
        "ONION.",
    ] {
        assert!(never_asked(name), "{name}");
    }
    for name in ["example.com", "onion.example.com", "myonion", "a.onionx", "notonion"] {
        assert!(!never_asked(name), "{name}");
    }
}

#[test]
fn resolve_a_answers_a_onion_name_before_any_query_starts() {
    let refused = RESOLVE_A.find("if super::never_asked::never_asked(name) {").expect("the check");
    let asked = RESOLVE_A.find("ask(iface, sockets, &mut lookup, now);").expect("the query");
    assert!(refused < asked);
    let after = &RESOLVE_A[refused..];
    assert!(after.starts_with(
        "if super::never_asked::never_asked(name) {\n        let line = b\"[NET-CORE] dns: a .onion or .local name is asked of no server\\n\";\n        let _ = debug_line(line.as_ref());\n        return err(sender_pid, req.request_id, E_NAME_INVALID, tx);"
    ));
}

/*
 * A .local name names a device on this network, which only multicast DNS
 * on the link answers (RFC 6762), and net.core sends none. Asked of the
 * server the lease named, it told that server and the path there which
 * devices this machine looks for at home or at work.
 */
#[test]
fn a_local_name_in_any_case_is_never_asked() {
    for name in ["printer.local", "NAS.LOCAL", "a.b.Local.", "local", "LOCAL."] {
        assert!(never_asked(name), "{name}");
    }
    for name in ["local.example.com", "mylocal", "a.localhost", "a.locale", "notlocal"] {
        assert!(!never_asked(name), "{name}");
    }
}

/// The one line a refused name is told with: plain words, and the name not
/// in it, so the serial log never holds a name looked up.
#[test]
fn a_refused_name_is_said_in_one_plain_line_without_it() {
    let at = RESOLVE_A.find("let line = b\"[NET-CORE] dns: a .onion").expect("the line");
    let line = &RESOLVE_A[at..at + RESOLVE_A[at..].find('\n').expect("end")];
    assert!(line.ends_with("asked of no server\\n\";"), "{line}");
    assert_eq!(RESOLVE_A.matches("asked of no server").count(), 1, "one line, said once");
}

/// The resolver's source files, by name.
const DNS_FILES: [(&str, &str); 6] = [
    ("resolve_a.rs", RESOLVE_A),
    ("settle.rs", include_str!("../../../capsule_net_core/src/server/handlers/dns/settle.rs")),
    ("answer.rs", include_str!("../../../capsule_net_core/src/server/handlers/dns/answer.rs")),
    (
        "answered_by.rs",
        include_str!("../../../capsule_net_core/src/server/handlers/dns/answered_by.rs"),
    ),
    (
        "unanswered.rs",
        include_str!("../../../capsule_net_core/src/server/handlers/dns/unanswered.rs"),
    ),
    ("asks.rs", include_str!("../../../capsule_net_core/src/server/handlers/dns/asks.rs")),
];

/*
 * The serial log is read by whoever holds the machine: a lookup's line names
 * the server that answered or that none did, never the name asked. Every
 * line the resolver writes is fixed text or a server's number, so no change
 * can slip a name in unseen.
 */
#[test]
fn no_line_the_resolver_writes_can_hold_a_name() {
    for (file, src) in DNS_FILES {
        assert!(!src.contains("format!"), "{file} builds text at run time");
        for (at, _) in src.match_indices("debug_line(") {
            let arg = &src[at + "debug_line(".len()..];
            let arg = &arg[..arg.find(')').unwrap_or(arg.len())];
            if arg.contains("bytes::") {
                continue; // the import
            }
            assert_eq!(arg.trim(), "line.as_ref(", "{file}");
            assert!(
                src.contains("let line = b\"[NET-CORE] dns: ")
                    || src.contains("let mut line = *b\"[NET-CORE] dns: "),
                "{file}: the line is a fixed text"
            );
        }
        assert!(
            !src.contains("extend_from_slice(name") && !src.contains("push_str(name"),
            "{file}"
        );
    }
}
