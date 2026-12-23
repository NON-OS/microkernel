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

//! The root of the caller of one request, as the gate reads it from the
//! kernel (server/fs_gate/caller_root.rs). It lives in the store so the
//! store, the gate and the handlers name one type, and the link store takes
//! it with no default.

use alloc::string::String;
use core::cell::{Cell, OnceCell};

/// The root of the caller of one request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CallerRoot {
    /// The kernel holds the caller to no root.
    Unrooted,
    /// The kernel holds the caller to this root.
    Rooted(String),
    /// Pid 0 acting for itself.
    Kernel,
    /// The kernel could not say; never read as unrooted.
    Unknown,
}

/// The one answer of a request: the kernel is asked at the first need, by
/// whichever gate, walk or handler needs it first, and never again, so a
/// pid that ends and is reused between two asks cannot answer twice.
pub struct OneRoot<'a> {
    answer: OnceCell<CallerRoot>,
    ask: Cell<Option<&'a dyn Fn() -> CallerRoot>>,
}

impl<'a> OneRoot<'a> {
    pub fn new(ask: &'a dyn Fn() -> CallerRoot) -> OneRoot<'a> {
        OneRoot { answer: OnceCell::new(), ask: Cell::new(Some(ask)) }
    }

    /// The answer, asked now if no one has asked it yet. An ask already
    /// spent with no answer kept cannot happen; it would read `Unknown`.
    pub fn get(&self) -> &CallerRoot {
        self.answer.get_or_init(|| self.ask.take().map_or(CallerRoot::Unknown, |ask| ask()))
    }
}
