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
//! The shell asks the registry for the capsule market on each call to it,
//! and keeps no mark that the market was missing or slow at its start, so a
//! market that comes up late is used once it is there.

const CALL: &str = include_str!("../../capsule_desktop_shell/src/server/handlers/market_call.rs");
const DISCOVER: &str = include_str!("../../capsule_desktop_shell/src/setup/discover/mod.rs");
const PEERS: &str = include_str!("../../capsule_desktop_shell/src/setup/prime/peers.rs");
const HEALTH: &str =
    include_str!("../../capsule_desktop_shell/src/setup/prime/run/healthcheck_peers.rs");

fn body<'a>(text: &'a str, head: &str) -> &'a str {
    let at = text.find(head).unwrap_or_else(|| panic!("no {head}"));
    let open = at + text[at..].find('{').expect("a body");
    let mut depth = 0;
    for (i, c) in text[open..].char_indices() {
        match c {
            '{' => depth += 1,
            '}' if depth == 1 => return &text[open..open + i + 1],
            '}' => depth -= 1,
            _ => {}
        }
    }
    panic!("unclosed {head}")
}

#[test]
fn each_market_call_looks_the_market_up_afresh() {
    let call = body(CALL, "pub(crate) fn call<");
    assert!(call.trim_start_matches('{').trim_start().starts_with("let port = market_port()?;"));
    let port = body(CALL, "fn market_port()");
    assert!(port.contains("service_lookup_into(SERVICE, Some(&mut port), Some(&mut pid))"));
    assert!(!CALL.contains("static "), "a market call keeps nothing between calls");
}

#[test]
fn no_mark_of_a_missing_market_is_kept_at_start() {
    for (name, text) in [("discover", DISCOVER), ("peers", PEERS), ("healthcheck", HEALTH)] {
        let code = text.lines().filter(|l| !l.trim_start().starts_with("//"));
        assert!(!code.clone().any(|l| l.contains("market")), "{name} decides about the market");
    }
}
