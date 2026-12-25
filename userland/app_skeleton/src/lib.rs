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

#![no_std]

extern crate alloc;

pub mod app;
pub mod clients;
pub mod discover;
pub mod input;
pub mod log_line;
pub mod paint;
pub mod runner;
pub mod scroll;
pub mod setup;
pub mod sidecar;
pub mod swap;
pub mod wire;

pub use app::{App, AppManifest, EventOutcome, WindowKind};
pub use clients::clipboard::{
    clipboard_copy, clipboard_paste, clipboard_paste_held, clipboard_paste_line,
};
pub use input::{
    feed, InputEvent, InputKind, KEY_BACKSPACE, KEY_BRIGHTNESS_DOWN, KEY_BRIGHTNESS_UP, KEY_DELETE,
    KEY_DOWN, KEY_END, KEY_ENTER, KEY_ESC, KEY_F1, KEY_F12, KEY_F6, KEY_HOME, KEY_INSERT, KEY_LEFT,
    KEY_LID_CLOSED, KEY_LID_OPENED, KEY_MUTE, KEY_PAGE_DOWN, KEY_PAGE_UP, KEY_POWER, KEY_RIGHT,
    KEY_SLEEP, KEY_TAB, KEY_UP, KEY_VOLUME_DOWN, KEY_VOLUME_UP, MOD_ALT, MOD_ALTGR, MOD_CAPS,
    MOD_CTRL, MOD_META, MOD_NUM, MOD_SHIFT,
};
pub use nonos_toolkit::decorations::window_for;
pub use paint::font_advance;
pub use paint::PaintBuffer;
pub use paint::{measure_ttf, measure_ttf_mono};
#[cfg(feature = "runtime")]
pub use runner::run;
pub use runner::run_loop;
pub use runner::work_rect::WorkRect;
