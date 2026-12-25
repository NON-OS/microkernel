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

//! One Set-Cookie line, or one `document.cookie = ...`, read into a cookie.

use alloc::string::ToString;

use super::attrs::Attrs;
use super::matching::{default_path, domain_match};
use super::suffix::is_public_suffix;
use super::types::{Cookie, SameSite};

/// The longest name and value together a cookie may have, RFC 6265bis 5.6.
pub const MAX_NAME_VALUE: usize = 4096;

/// Where the cookie came from: the request host and path, and whether it
/// arrived over https.
pub struct Origin<'a> {
    pub host: &'a str,
    pub path: &'a str,
    pub secure: bool,
}

/*
 * The steps of RFC 6265 section 5.2 and the storage checks of 5.3, with the
 * later the tightening of the draft where it closes a hole: a cookie a page script
 * sets can never be HttpOnly, a Secure cookie arrives only over https, and
 * the __Secure- and __Host- name prefixes mean what they promise.
 *
 * A Domain the host of the request does not sit under is refused outright. A
 * Domain that is a public suffix ("com", "co.uk", by the list in suffix.rs)
 * makes a host-only cookie when it is the host itself and is refused
 * otherwise, section 5.3 step 5, so one site cannot set a cookie for every
 * site under a suffix.
 */
/// The cookie `line` sets for a response from `at` at `now` (Unix seconds),
/// or `None` if it is to be ignored. `from_script` is a `document.cookie`
/// write rather than a header.
pub fn parse(line: &str, at: &Origin, now: i64, from_script: bool) -> Option<Cookie> {
    let mut parts = line.split(';');
    let pair = parts.next()?;
    let eq = pair.find('=')?;
    let name = pair[..eq].trim_matches(is_space);
    let value = pair[eq + 1..].trim_matches(is_space);
    if name.is_empty() || name.len() + value.len() > MAX_NAME_VALUE {
        return None;
    }
    if !name.chars().chain(value.chars()).all(allowed) {
        return None;
    }
    let mut attrs = Attrs::default();
    for attr in parts {
        attrs.feed(attr, now);
    }
    let host = at.host.to_ascii_lowercase();
    let (domain, host_only) = match attrs.domain {
        Some(d) if !domain_match(&host, &d) => return None,
        Some(d) if is_public_suffix(&d) && d != host => return None,
        Some(d) if is_public_suffix(&d) => (d, true),
        Some(d) => (d, false),
        None => (host, true),
    };
    let path = attrs.path.unwrap_or_else(|| default_path(at.path).to_string());
    if (attrs.secure && !at.secure) || (from_script && attrs.http_only) {
        return None;
    }
    let lower = name.to_ascii_lowercase();
    if lower.starts_with("__secure-") && !(attrs.secure && at.secure) {
        return None;
    }
    if lower.starts_with("__host-") && !(attrs.secure && at.secure && host_only && path == "/") {
        return None;
    }
    Some(Cookie {
        name: name.to_string(),
        value: value.to_string(),
        domain,
        host_only,
        path,
        secure: attrs.secure,
        http_only: attrs.http_only,
        /* None is taken only with Secure; without it, and with no
         * SameSite at all, the cookie is Lax. */
        same_site: match attrs.same_site {
            Some(SameSite::None) if !attrs.secure => SameSite::Lax,
            Some(kind) => kind,
            None => SameSite::Lax,
        },
        expires: attrs.max_age.or(attrs.expires),
        seq: 0,
    })
}

pub(super) fn is_space(c: char) -> bool {
    c == ' ' || c == '\t'
}

/* Control characters would let a value split the Cookie header it is
 * later written into. */
fn allowed(c: char) -> bool {
    c == '\t' || !(c.is_ascii_control())
}
