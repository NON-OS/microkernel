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

//! `PageInfoError`, the page tracking failure cases, with `PageInfoResult`,
//! `Display`, and a `From<&'static str>` for legacy strings.

use core::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PageInfoError {
    PageNotFound,
    PageAlreadyExists,
    NotInitialized,
    TooManyPages,
    InvalidAddress,
    RefCountUnderflow,
    PageLocked,
}

pub type PageInfoResult<T> = Result<T, PageInfoError>;

impl fmt::Display for PageInfoError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

impl From<&'static str> for PageInfoError {
    fn from(s: &'static str) -> Self {
        match s {
            "Page not found" => Self::PageNotFound,
            _ => Self::InvalidAddress,
        }
    }
}
