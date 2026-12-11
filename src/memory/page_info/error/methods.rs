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

//! `PageInfoError::as_str` gives the message of each page-info error, and
//! `is_recoverable` marks the not-found and already-exists cases.

use super::types::PageInfoError;

impl PageInfoError {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::PageNotFound => "Page not found",
            Self::PageAlreadyExists => "Page already exists",
            Self::NotInitialized => "Page info manager not initialized",
            Self::TooManyPages => "Maximum tracked pages exceeded",
            Self::InvalidAddress => "Invalid page address",
            Self::RefCountUnderflow => "Reference count underflow",
            Self::PageLocked => "Page is locked",
        }
    }

    pub fn is_recoverable(&self) -> bool {
        matches!(self, Self::PageNotFound | Self::PageAlreadyExists)
    }
}
