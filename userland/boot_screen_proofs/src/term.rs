// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! The console of the host in place of COM1 and the text console: it keeps
//! the lines written on this thread, and what the display showed at the last
//! when this thread is the one drawing it.

pub mod lines {
    use std::cell::RefCell;

    use crate::display::gop::{get_dimensions, get_pixel, is_initialized};
    use crate::display::tui::text::Sink;

    thread_local! {
        static KEPT: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
        static SHOWN: RefCell<Vec<u32>> = const { RefCell::new(Vec::new()) };
    }

    pub struct Lines;

    impl Sink for Lines {
        fn line(&mut self, s: &[u8]) {
            KEPT.with(|k| k.borrow_mut().push(s.iter().map(|&b| b as char).collect()));
            if crate::screen::drawing() && is_initialized() {
                let (w, h) = get_dimensions();
                let px = (0..h).flat_map(|y| (0..w).map(move |x| get_pixel(x, y)));
                SHOWN.with(|s| *s.borrow_mut() = px.collect());
            }
        }
    }

    pub fn any() -> bool {
        true
    }

    pub fn page() {}

    /// The pixels of the display when the last line was written.
    pub fn shown() -> Vec<u32> {
        SHOWN.with(|s| s.take())
    }

    /// The lines written since the last call.
    pub fn take() -> Vec<String> {
        KEPT.with(|k| k.borrow_mut().drain(..).collect())
    }
}
