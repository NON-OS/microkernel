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

//! One stored cookie, as RFC 6265 section 5.3 keeps it.

use alloc::string::String;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cookie {
    pub name: String,
    pub value: String,
    /// Lowercase, without a leading dot.
    pub domain: String,
    /// Set without a Domain attribute: sent to exactly this host and no
    /// subdomain of it.
    pub host_only: bool,
    pub path: String,
    /// Sent only over https.
    pub secure: bool,
    /// Never shown to page scripts.
    pub http_only: bool,
    /// Which requests from another site carry it (`SameSite`).
    pub same_site: SameSite,
    /// Unix seconds after which the cookie is gone; `None` lasts as long as
    /// the jar does, which is until the browser exits.
    pub expires: Option<i64>,
    /// Creation order, kept across a replacement, for ordering and eviction.
    pub seq: u64,
}

impl Cookie {
    pub fn expired(&self, now: i64) -> bool {
        self.expires.is_some_and(|at| at <= now)
    }
}

/// A cookie's SameSite attribute, as kept: which requests made from
/// another site carry it. A cookie set without one is Lax, and one set
/// None without Secure is Lax too.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SameSite {
    /// Only requests made from its own site.
    Strict,
    /// Those, and a navigation of the whole tab by GET from another site.
    Lax,
    /// Every request, Secure ones only.
    None,
}

/// Where a request is made from, as SameSite reads it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reach {
    /// From the cookie's own site, or by the reader from the browser
    /// itself: the address bar, a bookmark, history, a reload.
    Same,
    /// A navigation of the whole tab by GET, from a page of another site.
    CrossGet,
    /// Anything else from another site: a POST navigation, or what a page
    /// pulls in.
    Cross,
}

impl SameSite {
    /// Whether a request of `reach` carries a cookie of this kind.
    pub fn sent(self, reach: Reach) -> bool {
        match (self, reach) {
            (_, Reach::Same) => true,
            (SameSite::Strict, _) => false,
            (SameSite::Lax, Reach::CrossGet) => true,
            (SameSite::Lax, Reach::Cross) => false,
            (SameSite::None, _) => true,
        }
    }
}
