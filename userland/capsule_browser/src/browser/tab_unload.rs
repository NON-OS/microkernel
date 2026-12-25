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

//! A tab out of view letting go of its page to save memory, and loading
//! it again when it is shown (`ui::tab_rest` says when and which).

use alloc::string::String;

use nonos_libc::mk_uptime_ms;

use crate::browser::fonts::font_resident::{self, PROCESS_FONT_BYTES};
use crate::browser::omnibox::Change;
use crate::browser::state::{NavFrom, Origin, State};
use crate::browser::tab_focus::release;
use crate::browser::tabs::Tabs;
use crate::browser::ui::tab_rest::{pick, short, Seen, Short, UNLOADED};

/* How long the reader is told why the tab is loading again. */
const NOTICE_MS: i64 = 8_000;

impl Tabs {
    /// Unload the tab `pick` chooses with `room` bytes left and what is
    /// left for every page's JavaScript and every tab's fonts; true when
    /// one was.
    pub fn unload_one(&mut self, room: u64) -> bool {
        let scripts = nonos_qjs::pool::ALL_SCRIPTS.saturating_sub(nonos_qjs::pool::held());
        let fonts = PROCESS_FONT_BYTES.saturating_sub(font_resident::held());
        let short = short(room, scripts, fonts);
        if short == Short::No {
            return false;
        }
        let mut seen = [Seen::default(); crate::browser::tabs::MAX_TABS];
        for (t, s) in seen.iter_mut().zip(self.list.iter()) {
            *t = Seen {
                kept: !s.unloaded && (s.page_dom.is_some() || s.document.is_some()),
                engine: s.engine.is_some(),
                faces: s.scope.has_faces(),
                busy: s.loading(),
                saving: s.downloaded.is_some(),
                used: s.used,
            };
        }
        match pick(short, self.active, &seen[..self.list.len()]) {
            Some(i) => self.unload(i),
            None => false,
        }
    }

    /// Tab `i`, out of view, keeps its address, title, group, history,
    /// proxy, route and jar, and lets go of everything else; it loads again when
    /// shown. The tab in view is never unloaded.
    pub fn unload(&mut self, i: usize) -> bool {
        if i >= self.list.len() || i == self.active {
            return false;
        }
        let mut s = self.fresh();
        let old = &mut self.list[i];
        s.group = old.group;
        s.used = old.used;
        s.unloaded = true;
        core::mem::swap(&mut s.title, &mut old.title);
        core::mem::swap(&mut s.ui.current_url, &mut old.ui.current_url);
        core::mem::swap(&mut s.ui.last_target, &mut old.ui.last_target);
        core::mem::swap(&mut s.ui.history, &mut old.ui.history);
        core::mem::swap(&mut s.scope, &mut old.scope);
        core::mem::swap(&mut s.proxy, &mut old.proxy);
        s.scope.forget_faces();
        release(core::mem::replace(old, s));
        true
    }
}

/// A tab shown again after it was unloaded loads its page once more, in
/// place in its history, and says why.
pub fn come_back(s: &mut State) {
    if !core::mem::take(&mut s.unloaded) {
        return;
    }
    let url = match s.ui.current_url.is_empty() {
        false => s.ui.current_url.clone(),
        true => s.ui.last_target.clone(),
    };
    if url.is_empty() {
        return;
    }
    s.status = alloc::format!("loading {}", url);
    s.pending_nav = Some(url);
    s.nav_from = NavFrom::Reader;
    s.suppress_history_push = true;
    s.ui.origin = Origin::User;
    s.ui.notice = Some((String::from(UNLOADED), mk_uptime_ms() + NOTICE_MS));
    s.mark(Change::Toolbar);
}
