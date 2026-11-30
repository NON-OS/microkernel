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

//! One jar per network, every Set-Cookie line of a response, and deletion
//! with a past date while the clock is still unset.

use super::{https, NOW};
use crate::browser::cookie::absorb::set_cookie_lines;
use crate::browser::cookie::clock::{unix_secs, FLOOR};
use crate::browser::cookie::jar::Jar;
use crate::browser::cookie::jars::Jars;
use crate::browser::cookie::parse::parse;
use crate::browser::net::mixnet::Network;

#[test]
fn a_cookie_set_on_one_network_is_never_sent_on_another() {
    let mut jars = Jars::new();
    let at = https("site.example");
    let c = parse("track=me; Path=/", &at, NOW, false).expect("c");
    jars.of(Network::Nym).set(c, true, false, NOW);
    assert_eq!(jars.get(Network::Nym).header("site.example", "/", true, false, NOW), "track=me");
    assert_eq!(jars.get(Network::Direct).header("site.example", "/", true, false, NOW), "");
    assert_eq!(jars.get(Network::Tor).header("site.example", "/", true, false, NOW), "");
}

#[test]
fn every_set_cookie_line_of_a_response_is_read() {
    let raw = b"HTTP/1.1 302 Found\r\nLocation: /home\r\nSet-Cookie: a=1; Path=/\r\nset-cookie: b=2\r\nContent-Length: 0\r\n\r\n";
    assert_eq!(set_cookie_lines(raw), ["a=1; Path=/", "b=2"]);
    assert!(set_cookie_lines(b"HTTP/1.1 200 OK\r\nSet-Cookie: a=1").is_empty(), "no whole head");
    let body = b"HTTP/1.1 200 OK\r\n\r\nSet-Cookie: x=1\r\n\r\n";
    assert!(set_cookie_lines(body).is_empty(), "a body line is not a header");
}

#[test]
fn an_unset_clock_still_deletes_with_a_past_date() {
    assert_eq!(unix_secs(5_000), FLOOR, "a clock never set reads as the floor");
    assert_eq!(unix_secs(NOW * 1000), NOW);
    let mut jar = Jar::new();
    let at = https("a.example");
    let c = parse("a=1; Path=/", &at, FLOOR, false).expect("c");
    jar.set(c, true, false, FLOOR);
    let gone =
        parse("a=; Path=/; Expires=Thu, 01 Jan 1970 00:00:00 GMT", &at, FLOOR, false).expect("c");
    jar.set(gone, true, false, FLOOR);
    assert_eq!(jar.header("a.example", "/", true, false, FLOOR), "");
}
