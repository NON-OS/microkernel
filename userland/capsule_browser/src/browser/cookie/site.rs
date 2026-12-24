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

//! The site a host belongs to: its registrable domain, the one label above
//! its public suffix (the list in suffix.rs). Two hosts of one site may
//! share cookies; a host of another site is a third party to a page, and
//! its cookies are neither sent nor kept for what that page pulls in.

use alloc::string::String;

use super::suffix::is_public_suffix;

/// The registrable domain of `host`, lower case and without a trailing dot.
/// An address, and a host that is itself a public suffix, is its own site.
pub fn site(host: &str) -> String {
    let host = host.trim_end_matches('.').to_ascii_lowercase();
    if host.contains(':') || host.bytes().all(|b| b.is_ascii_digit() || b == b'.') {
        return host;
    }
    let mut above = None;
    let mut at = 0;
    loop {
        let rest = &host[at..];
        if is_public_suffix(rest) {
            return String::from(above.unwrap_or(rest));
        }
        above = Some(rest);
        match rest.find('.') {
            Some(dot) => at += dot + 1,
            None => return host,
        }
    }
}
