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

//! What nslookup says when a name gets no address.

use super::nslookup_words::{failed, NO_LOOKUP};

/*
 * Every failure said "nslookup: not resolved", whether the name server never
 * answered, the name had no address, or this machine had no address to ask
 * from. Each now says which.
 */
#[test]
fn each_reason_is_said_apart_and_in_plain_words() {
    let codes = [None, Some(6), Some(9), Some(10), Some(11), Some(12), Some(99)];
    let lines: Vec<&[u8]> = codes.iter().map(|c| failed(*c)).collect();
    let known = &lines[..codes.len() - 1];
    for (i, a) in known.iter().enumerate() {
        for b in &known[i + 1..] {
            assert_ne!(a, b, "two reasons read alike");
        }
    }
    for line in lines.iter().chain([&NO_LOOKUP]) {
        let said = core::str::from_utf8(line).expect("utf-8").to_lowercase();
        assert!(said.starts_with("nslookup: "), "{said}");
        for jargon in ["dns", "servfail", "errno", "not resolved", "lease", "timeout"] {
            assert!(!said.contains(jargon), "{said}: {jargon}");
        }
    }
}

const NSLOOKUP: &str =
    include_str!("../../../capsule_terminal/src/command/builtin/nox/nslookup.rs");

#[test]
fn nslookup_says_the_reason_net_dns_gave() {
    assert!(!NSLOOKUP.contains("not resolved") && !NSLOOKUP.contains("dns unavailable"));
    assert!(NSLOOKUP.contains("nslookup_words::failed(Some(code))"));
    assert!(NSLOOKUP.contains("nslookup_words::failed(None)"));
}

/// A name with only an IPv6 address gets no IPv4 one, and the line says why
/// in words.
#[test]
fn a_name_with_no_ipv4_address_says_ipv6_is_not_supported_yet() {
    let said = core::str::from_utf8(failed(Some(10))).expect("utf-8");
    assert!(said.ends_with("This system uses IPv4; IPv6 isn't supported yet."), "{said}");
}
