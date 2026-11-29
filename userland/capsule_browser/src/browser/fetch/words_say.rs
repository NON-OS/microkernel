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

//! The small pieces the fetch error sentences are built from: a code made a
//! sentence, the service a request went to, and a span of time in words.

use alloc::format;
use alloc::string::String;

use crate::browser::net::mixnet::{Network, Way};

/// `line` as a sentence: a capital first, and a full stop unless it ends
/// with one already.
pub fn sentence(line: &str) -> String {
    let line = line.trim();
    let mut out = String::with_capacity(line.len() + 1);
    let mut chars = line.chars();
    if let Some(first) = chars.next() {
        out.extend(first.to_uppercase());
        out.push_str(chars.as_str());
    }
    if !out.ends_with(['.', '!', '?', ':']) {
        out.push('.');
    }
    out
}

/// The service a request through `way` goes to.
pub(super) fn service(way: Way) -> &'static str {
    match way {
        Way::Proxy { net: Network::Tor, .. } => "net.anon",
        Way::Proxy { .. } => "net.socks5",
        Way::Direct | Way::Refused(_) => "the SOCKS proxy you set",
    }
}

/// A span of milliseconds as a person says it.
pub(super) fn span(ms: i64) -> String {
    match ms / 1_000 {
        s if s >= 120 && s % 60 == 0 => format!("{} minutes", s / 60),
        s => format!("{s} seconds"),
    }
}
