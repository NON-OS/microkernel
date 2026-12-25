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

//! The attributes of a Set-Cookie line, each read as RFC 6265 section 5.2 says.

use alloc::string::{String, ToString};

use super::parse::is_space;
use super::types::SameSite;

/// Attribute values longer than this are ignored, RFC 6265bis 5.6.
pub(super) const MAX_ATTRIBUTE: usize = 1024;

#[derive(Default)]
pub(super) struct Attrs {
    pub(super) expires: Option<i64>,
    pub(super) max_age: Option<i64>,
    pub(super) domain: Option<String>,
    pub(super) path: Option<String>,
    pub(super) secure: bool,
    pub(super) http_only: bool,
    pub(super) same_site: Option<SameSite>,
}

impl Attrs {
    pub(super) fn feed(&mut self, attr: &str, now: i64) {
        let (key, value) = match attr.find('=') {
            Some(eq) => (&attr[..eq], &attr[eq + 1..]),
            None => (attr, ""),
        };
        let key = key.trim_matches(is_space);
        let value = value.trim_matches(is_space);
        if value.len() > MAX_ATTRIBUTE {
            return;
        }
        if key.eq_ignore_ascii_case("expires") {
            if let Some(at) = super::date::cookie_date(value) {
                self.expires = Some(at);
            }
        } else if key.eq_ignore_ascii_case("max-age") {
            if let Some(secs) = max_age(value) {
                /* Zero or less means now: the cookie is deleted. */
                self.max_age = Some(if secs <= 0 { i64::MIN } else { now.saturating_add(secs) });
            }
        } else if key.eq_ignore_ascii_case("domain") {
            let d = value.strip_prefix('.').unwrap_or(value);
            if !d.is_empty() {
                self.domain = Some(d.to_ascii_lowercase());
            }
        } else if key.eq_ignore_ascii_case("path") {
            self.path = value.starts_with('/').then(|| value.to_string());
        } else if key.eq_ignore_ascii_case("secure") {
            self.secure = true;
        } else if key.eq_ignore_ascii_case("httponly") {
            self.http_only = true;
        } else if key.eq_ignore_ascii_case("samesite") {
            /* A value it does not know is Lax, RFC 6265bis 5.6.7. */
            self.same_site = Some(match value {
                v if v.eq_ignore_ascii_case("strict") => SameSite::Strict,
                v if v.eq_ignore_ascii_case("none") => SameSite::None,
                _ => SameSite::Lax,
            });
        }
    }
}

/// A Max-Age value: an optional minus and digits, nothing else.
fn max_age(value: &str) -> Option<i64> {
    let digits = value.strip_prefix('-').unwrap_or(value);
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    /* More digits than an i64 holds is a very long time, not an error. */
    let n = digits.parse::<i64>().unwrap_or(i64::MAX);
    Some(if value.starts_with('-') { -n } else { n })
}
