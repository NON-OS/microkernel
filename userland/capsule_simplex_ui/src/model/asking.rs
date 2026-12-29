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

//! A contact request is taken only with its asker in sight: the notice that
//! names who asks, drawn whole by the last frame. The header painter says
//! whether it drew the notice whole; Ctrl+A or `/accept` with any other
//! notice up shows the oldest request's first and takes nothing.

use alloc::format;
use alloc::string::String;
use core::sync::atomic::{AtomicBool, Ordering};

static WHOLE: AtomicBool = AtomicBool::new(false);

/// What the notice says of a request from `name`: the name whole, in quotes
/// as the window's notices carry a name, never cut short as they are.
pub fn words(name: &str) -> String {
    format!("“{name}” asks to connect; Ctrl+A accepts")
}

/// The last frame drew the notice whole, every word of it, or did not.
pub fn drawn(whole: bool) {
    WHOLE.store(whole, Ordering::Relaxed);
}

/// Whether the last frame drew the notice whole.
pub fn whole() -> bool {
    WHOLE.load(Ordering::Relaxed)
}
