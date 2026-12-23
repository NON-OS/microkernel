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

//! What ping says when it cannot ping: plain words, never a protocol's terms.

use super::ping_words::*;

const LINES: [&[u8]; 10] = [
    NO_LOOKUP,
    LOOKUP_SILENT,
    NO_ADDRESS,
    UNKNOWN,
    NO_NETWORK,
    NOT_READY,
    NO_ROUTE,
    UNREACHABLE,
    NO_REPLY,
    SEND_FAILED,
];

const SOURCES: [(&str, &str); 4] = [
    ("prepare.rs", include_str!("../../../capsule_terminal/src/command/builtin/ping/prepare.rs")),
    ("run.rs", include_str!("../../../capsule_terminal/src/command/builtin/ping/run.rs")),
    (
        "emit_probe.rs",
        include_str!("../../../capsule_terminal/src/command/builtin/ping/emit_probe.rs"),
    ),
    ("emit_seq.rs", include_str!("../../../capsule_terminal/src/command/builtin/ping/emit_seq.rs")),
];

/*
 * A failed ping said "dns lookup failed (servfail)", "destination
 * unreachable (no ARP reply)" and "net unavailable": the names of protocols
 * and codes, not what happened.
 */
#[test]
fn every_failure_is_said_in_plain_words() {
    for line in LINES {
        let said = core::str::from_utf8(line).expect("utf-8");
        let low = said.to_lowercase();
        for jargon in
            ["dns", "servfail", "arp", "icmp", "net unavailable", "timed out", "errno", "(", "6s"]
        {
            assert!(!low.contains(jargon), "{said}: {jargon}");
        }
        assert!(said == "no reply in time" || said.starts_with("ping: "), "{said}");
    }
}

#[test]
fn every_failure_line_comes_from_the_words() {
    for (file, src) in SOURCES {
        for old in ["b\"ping: ", "b\"no route", "b\"request timed out"] {
            assert!(!src.contains(old), "{file} still writes {old}");
        }
        assert!(src.contains("words::"), "{file}");
    }
}

#[test]
fn a_name_with_no_ipv4_address_says_ipv6_is_not_supported_yet() {
    let said = core::str::from_utf8(NO_ADDRESS).expect("utf-8");
    assert!(said.ends_with("This system uses IPv4; IPv6 isn't supported yet."), "{said}");
}
