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

//! A request a failed test sent twice, with another check after each, is
//! named with both checks; a request sent once, one sent before in another
//! test, or a check that is no assertion says nothing.

use agent_forge::forge::{red, Applied};

/// What 43-url-shortener was told in attempt six of a run, cut down.
const REPORT: &str = "    def test_shorten_and_redirect_raw(srv):\n        port, _ = srv\n        \
    st, _, body = raw(port, \"POST\", \"/shorten\", {\"url\": \"https://example.com/a\"})\n        \
    assert st == 201 and body == {\"code\": \"1\"}\n        \
    st, loc, _ = raw(port, \"GET\", \"/1\")\n        assert st == 302\n        \
    st, _, body = raw(port, \"POST\", \"/shorten\", {\"url\": \"https://example.com/a\"})\n\
    >       assert st == 200 and body[\"code\"] == \"1\"\n\
    E       assert (201 == 200)\n";

/// The note for the report, as far as both checks.
const NAMED: &str = "The test sends `raw(port, \"POST\", \"/shorten\", {\"url\": \
    \"https://example.com/a\"})` twice and checks each answer: first `assert st == 201 and \
    body == {\"code\": \"1\"}`, then `assert st == 200 and body[\"code\"] == \"1\"`, which failed.";

fn told(report: &str) -> String {
    red(&[], &Applied::default(), "", report, None)
}

#[test]
fn a_request_sent_twice_is_named_with_both_checks() {
    assert!(told(REPORT).contains(NAMED), "{}", told(REPORT));
    let between =
        REPORT.replace("        assert st == 302\n", "        assert st == 302\n        x = 1\n");
    assert!(told(&between).contains(NAMED), "{}", told(&between));
}

#[test]
fn a_request_sent_once_or_in_another_test_says_nothing() {
    let other = REPORT.replacen(
        "\"https://example.com/a\"})\n        assert st == 201",
        "\"https://b\"})\n        assert st == 201",
        1,
    );
    let earlier = REPORT.replace("        port, _ = srv\n", "").replacen(
        "    def test_shorten_and_redirect_raw(srv):\n",
        "",
        1,
    );
    let earlier = earlier.replacen(
        "        assert st == 201",
        "    def test_b(srv):\n        assert st == 201",
        1,
    );
    let unchecked = REPORT.replace("assert st == 201 and", "check(st) and");
    let called = REPORT.replace(">       assert st == 200", ">       x = 200");
    let unbound = REPORT
        .replace("        st, _, body = raw(port, \"POST\"", "        st.x = raw(port, \"POST\"");
    let second = "        st, _, body = raw(port, \"POST\", \"/shorten\", {\"url\": \"https://example.com/a\"})\n>";
    let plain = REPORT.replace(second, "        port, _ = srv\n>");
    let plain = plain.replacen("= srv\n", "= srv\n        assert port\n", 1);
    for report in [other, earlier, unchecked, called, unbound, plain] {
        assert!(!told(&report).contains("twice and checks"), "{report}");
    }
}
