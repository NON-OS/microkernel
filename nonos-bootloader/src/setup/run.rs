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

//! The loop of kernel setup: a key or a tick into the flow (flow.rs), and
//! what it asks for done on the firmware.

use uefi::prelude::*;

use super::flow::{Act, Flow, Page, Settle};
use super::keys::poll;
use super::model::{mode_size, Model};
use super::screen::draw;
use crate::display::boot::ledger::clock::Watch;
use crate::display::boot::quiet::set_quiet;
use crate::display::gop::{change, get_dimensions, is_initialized};
use crate::display::init_boot_screen;
use crate::display::scenes::forget;
use crate::handoff::types::setup::MODE;
use crate::log::logger::{log_info, log_warn};

/// How long the loop rests when no key is there.
const REST_MS: u32 = 50;
/// More keys than a firmware keeps: a port that never runs dry ends here.
const TYPED: usize = 256;

/// Whether the values are to be saved. `by_itself`: nobody asked for setup.
pub(super) fn run(
    st: &SystemTable<Boot>,
    m: &mut Model,
    by_itself: bool,
    note: &'static [u8],
) -> bool {
    log_info("setup", if by_itself { "open: no settings are saved" } else { "open: asked for" });
    let bs = st.boot_services();
    set_quiet(false);
    forget();
    let mut flow = Flow::new(by_itself);
    flow.note = note;
    draw(&flow, m, true);
    let (mut watch, mut rested) = (Watch::start(), 0);
    let save = loop {
        /* What is drawn by now is read before a key can answer it. */
        if flow.came_up() {
            drop_typed(bs);
            (watch, rested) = (Watch::start(), 0);
        }
        let key = poll(bs);
        match flow.step(m, key, watch.more(rested)) {
            Act::Nothing => {}
            Act::Draw => draw(&flow, m, key.is_some()),
            Act::SetMode(value) => {
                if !show(bs, value) {
                    flow.mode_refused(m);
                }
                draw(&flow, m, true);
            }
            Act::Save => break true,
            Act::Start => break false,
        }
        rested = if key.is_none() { REST_MS } else { 0 };
        bs.stall(rested as usize * 1000);
    };
    debug_assert!(!matches!(flow.page, Page::KeepMode { .. }));
    /* A resolution tried and let go must not reach the kernel. */
    show(bs, m.effective()[MODE]);
    forget();
    if is_initialized() {
        init_boot_screen();
    }
    save
}

/// Drop the keys typed before now.
fn drop_typed(bs: &BootServices) {
    for _ in 0..TYPED {
        if poll(bs).is_none() {
            break;
        }
    }
}

/// How long a message about the save stays, or until a key.
const TELL_S: u32 = 8;

/// Say what did not hold, on the setup screen and in the log, then go on.
pub(super) fn tell(st: &SystemTable<Boot>, m: &Model, words: &'static [u8]) {
    log_warn("setup", core::str::from_utf8(words).unwrap_or("not saved"));
    let bs = st.boot_services();
    draw(&Flow::telling(words, TELL_S), m, true);
    drop_typed(bs);
    let (mut settle, mut watch) = (Settle::new(), Watch::start());
    let (mut left, mut passed, mut rested) = (TELL_S, 0, 0);
    while left > 0 {
        let key = poll(bs);
        let ms = watch.more(rested);
        if key.is_none() {
            settle.pass(ms);
        } else if settle.key() {
            break;
        }
        passed += ms;
        let now = TELL_S.saturating_sub(passed / 1000);
        if now != left && now > 0 {
            draw(&Flow::telling(words, now), m, false);
        }
        left = now;
        rested = if key.is_none() { REST_MS } else { 0 };
        bs.stall(rested as usize * 1000);
    }
    forget();
    init_boot_screen();
}

/// Set the resolution `value` stands for.
fn show(bs: &BootServices, value: u8) -> bool {
    let size = mode_size(value).unwrap_or(change::native());
    if !is_initialized() || get_dimensions() == size {
        return true;
    }
    forget();
    change::set(bs, size)
}
