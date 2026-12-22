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
//! The jar's bound: the expired dropped, then the oldest of a domain past
//! its share, then the oldest of all past the jar's whole, in the order a
//! cookie was first set.

use super::super::types::Cookie;
use super::{Jar, MAX_COOKIES, MAX_PER_DOMAIN};

impl Jar {
    pub(super) fn evict(&mut self, domain: &str, now: i64) {
        self.cookies.retain(|c| !c.expired(now));
        while self.cookies.iter().filter(|c| c.domain == domain).count() > MAX_PER_DOMAIN {
            self.drop_oldest(|c| c.domain == domain);
        }
        while self.cookies.len() > MAX_COOKIES {
            self.drop_oldest(|_| true);
        }
    }

    fn drop_oldest(&mut self, pick: impl Fn(&Cookie) -> bool) {
        let oldest = self
            .cookies
            .iter()
            .enumerate()
            .filter(|(_, c)| pick(c))
            .min_by_key(|(_, c)| c.seq)
            .map(|(i, _)| i);
        if let Some(i) = oldest {
            self.cookies.remove(i);
        }
    }
}
