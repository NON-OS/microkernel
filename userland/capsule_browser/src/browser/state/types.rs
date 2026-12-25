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

use alloc::string::String;

#[derive(Clone)]
pub struct ProxyConfig {
    pub host: String,
    pub port: u16,
}

/// Who started the navigation now pending or loading, as the SameSite
/// rules of its cookies read it (`cookie::nav_reach`).
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum NavFrom {
    /// The reader, from the browser itself: the address bar, a bookmark,
    /// history, a reload, a tab coming back.
    Reader,
    /// A page of this site: a link clicked on it, a form sent from it, or
    /// its script.
    Page(String),
    /// A hop of this navigation was already made from another site, so
    /// every later hop of it is too.
    Crossed,
}

impl NavFrom {
    /// From the page committed at `base`; the reader's when none is.
    pub fn page(base: Option<&crate::browser::url::Url>) -> NavFrom {
        match base {
            Some(u) => NavFrom::Page(crate::browser::cookie::site::site(&u.host)),
            None => NavFrom::Reader,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum View {
    Home,
    Page,
}
