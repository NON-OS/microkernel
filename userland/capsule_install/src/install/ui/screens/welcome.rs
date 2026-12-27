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

//! What this does, and what it is about to write: the image this machine
//! booted, with the verdict the bootloader recorded about it. A person
//! reads the verdict before they pick a disk. On an installed NØNOS, a row
//! under it prepares the computer for an update (`welcome_prepare.rs`),
//! whether or not there is an image to install.

use nonos_brand::screen::canvas::Canvas;
use nonos_brand::screen::facts::fact;
use nonos_brand::screen::ink::Style;
use nonos_brand::screen::lines::flow;
use nonos_brand::screen::theme::{HINT, REFUSED};

use super::reason::reason;
use super::section::section;
use super::welcome_prepare::prepare_row;
use crate::install::format::{bytes, hex_prefix};
use crate::install::full::{active, setup_kept};
use crate::install::state::State;

const INTRO: &str = "The disk you choose is erased and gets this system, its store and an \
encrypted data volume. Nothing else is touched.";

pub fn paint(state: &State, cv: &mut Canvas) {
    let l = cv.l;
    if !state.read {
        return;
    }
    let Some(image) = &state.image else {
        let why = state.notice.as_deref().unwrap_or("the image is not available");
        let head = "Nothing can be installed from this boot";
        let y = section(cv, l.body_y, head, &reason(why), REFUSED);
        // P works here too, and its answer has to be seen.
        if state.installed {
            prepare_row(state, cv, y);
        }
        return;
    };
    let y = flow(cv, (l.col_x, l.body_y), l.col_w, INTRO, Style::Hint, HINT) + l.gap;
    let mut y = fact(cv, y, "bootloader", &bytes(image.loader.len() as u64), Style::Hint);
    y = fact(cv, y, "kernel", &bytes(image.kernel.len() as u64), Style::Hint);
    let measured = hex_prefix(&state.boot.kernel_blake3);
    y = fact(cv, y, "kernel measurement", &measured, Style::Code);
    y = fact(cv, y, "boot verdict", state.boot.verdict(), Style::Hint);
    let secure = if state.boot.secure_boot { "on" } else { "off" };
    y = fact(cv, y, "firmware secure boot", secure, Style::Hint);
    y = fact(cv, y, "TPM", state.boot.tpm.text(), Style::Hint);
    if active() {
        let answers = if setup_kept() { "carried to the disk" } else { "none kept on this boot" };
        y = fact(cv, y, "setup answers", answers, Style::Hint);
    }
    if state.installed {
        prepare_row(state, cv, y + l.gap);
    }
}
