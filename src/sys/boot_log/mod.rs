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

//! The boot log console: serial lines with optional framebuffer rendering,
//! leveled output calls, notice and panic screens, and the text drawing
//! reused for the consent strip.

mod draw;
mod font;
mod init;
mod notice_screen;
mod output;
mod owner;
mod panic_screen;
mod render;
mod screen;
mod state;

/// The text drawing of the console, for the consent strip of the workbench.
pub(crate) use draw::{fill_rect, scale};
pub(crate) use font::get_char_bitmap;
pub use init::{init_after_fb, take_screen};
pub use notice_screen::{show_notice, stop_at_notice};
pub use output::{error, fatal_line, info, mirror, ok, stage, warn};
pub use owner::{disable_display, has_screen, on_screen, yield_screen};
pub(crate) use panic_screen::draw_text;
pub use panic_screen::{note as panic_note, show as panic_screen};
