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

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use crate::browser::omnibox::Change;
use crate::browser::state::State;
use crate::browser::ui::tab_rest::FULL;

/// The most tabs the window holds; a tab out of view is unloaded to
/// save memory when room runs short (`ui::tab_rest`).
pub const MAX_TABS: usize = 10;

/* How long the reader is told no tab can be opened. */
const FULL_MS: i64 = 6_000;

/// One page state per tab, boxed: a page's script engine holds a raw
/// pointer into its `page_dom`, which must not move when the list grows or
/// an earlier tab closes.
pub struct Tabs {
    pub list: Vec<Box<State>>,
    pub active: usize,
}

impl Tabs {
    pub fn new() -> Self {
        Tabs { list: vec![Box::new(State::new())], active: 0 }
    }

    pub fn active(&self) -> &State {
        &self.list[self.active]
    }

    pub fn active_mut(&mut self) -> &mut State {
        &mut self.list[self.active]
    }

    /// A blank page with the window's SOCKS proxy, search and geometry. The
    /// network the reader chose is the window's, and goes with it.
    pub(super) fn fresh(&self) -> Box<State> {
        let cur = self.active();
        let mut s = Box::new(State::new());
        s.proxy = cur.proxy.clone();
        s.ui.search.clone_from(&cur.ui.search);
        (s.viewport_w, s.viewport_h, s.layout) = (cur.viewport_w, cur.viewport_h, cur.layout);
        s
    }

    /// Opens a blank tab in `group` and shows it.
    pub fn open(&mut self, group: Option<u8>) -> bool {
        if self.list.len() >= MAX_TABS {
            let until = nonos_libc::mk_uptime_ms() + FULL_MS;
            self.active_mut().ui.notice = Some((String::from(FULL), until));
            self.active_mut().mark(Change::Toolbar);
            return false;
        }
        let mut s = self.fresh();
        s.group = group;
        self.list.push(s);
        self.switch(self.list.len() - 1)
    }
}
