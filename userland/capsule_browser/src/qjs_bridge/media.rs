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

//! The matchMedia of a script, judged as the page @media rules are.

use core::ffi::c_void;

use crate::browser::css::color::media_query_matches;
use crate::browser::layout::boxmodel::page_q;
use crate::qjs_dom::{cstr, dom};

/// Whether the media query list `query` holds for the viewport of the document:
/// 1 when it does, 0 when not.
///
/// The answer comes from the same parser the stylesheet @media blocks are
/// judged by, at the same viewport, so a page asking `(min-width: 768px)` on
/// a wide window draws its wide layout and one asking `(max-width: 767px)`
/// agrees with its own stylesheet.
///
/// # Safety
/// As for every DOM callback: `host` is the page DOM, and strings end in a NUL.
#[no_mangle]
pub unsafe extern "C" fn njs_dom_media_matches(host: *mut c_void, query: *const u8) -> i32 {
    let (w, h) = dom(host).viewport;
    media_query_matches(&cstr(query), w, h) as i32
}

/// The window measures a script reads as `innerWidth`, `innerHeight`,
/// `devicePixelRatio` and `screen`, by `which` (Dom::window_metric).
///
/// # Safety
/// As for every DOM callback: `host` is the page DOM, and strings end in a NUL.
#[no_mangle]
pub unsafe extern "C" fn njs_dom_window(host: *mut c_void, which: i32) -> i32 {
    dom(host).window_metric(which, page_q())
}
