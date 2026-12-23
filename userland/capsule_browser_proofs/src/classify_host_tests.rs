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

//! Which hosts the address bar takes for a public, local or onion host, and
//! how a search query is encoded.

use crate::browser::omnibox::parts::{encode_query, host_kind, HostKind};

#[test]
fn host_recognition() {
    assert_eq!(host_kind("example.com"), Some(HostKind::Public));
    assert_eq!(host_kind("xn--bcher-kva.example"), Some(HostKind::Public));
    assert_eq!(host_kind("127.0.0.1:80"), Some(HostKind::Local));
    assert_eq!(host_kind("search.onion"), Some(HostKind::Onion));
    assert_eq!(host_kind("SEARCH.Onion:8080"), Some(HostKind::Onion));
    assert_eq!(host_kind("search.anyone"), Some(HostKind::Public), ".anyone is no onion suffix");
    assert_eq!(host_kind("onion"), None, "a bare word is a search");
    assert_eq!(host_kind("a.b.c.999"), None);
    assert_eq!(host_kind("file.txt2"), None);
    assert_eq!(host_kind("-bad.com"), None);
    assert_eq!(host_kind("example.com:0"), None);
    assert_eq!(host_kind("255.255.255.255"), Some(HostKind::Local));
    assert_eq!(host_kind("256.1.1.1"), None);
    let label = "a".repeat(63);
    assert_eq!(host_kind(&alloc::format!("{label}.com")), Some(HostKind::Public));
    assert_eq!(host_kind(&alloc::format!("{label}b.com")), None, "a label is 63 at most");
    assert_eq!(encode_query("a b&c"), "a+b%26c");
}
