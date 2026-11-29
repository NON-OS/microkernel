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

//! Tab, and the completion menu it opens.
//!
//! One candidate is put in whole. Several that share a longer start put that
//! start in. Otherwise the menu opens below the line; Tab and Down walk it,
//! Shift-Tab and Up walk back, Left and Right move a column in a grid, and
//! the entry walked to is put in the line as it is reached. Enter keeps it,
//! Escape or Ctrl-G puts back what was typed, and any other key keeps it
//! and then does what it does.

use super::catalog::{Catalog, Kind};
use super::complete::{candidates, common_start, context, replacement};
use super::editor::{Editor, Menu};
use super::key::Key;
use super::undo::Change;
use alloc::vec::Vec;

impl Editor {
    pub(super) fn tab(&mut self, cat: &dyn Catalog, out: &mut Vec<u8>) {
        let ctx = context(self.buf.as_bytes(), self.buf.cursor());
        let items = candidates(&ctx, cat);
        match items.len() {
            0 => return,
            1 => {
                let text = replacement(&ctx, &items[0].name, items[0].kind, true);
                self.replace(ctx.start, ctx.cursor, &text);
            }
            _ => match common_start(&ctx, &items) {
                Some(start) => {
                    let text = replacement(&ctx, &start, Kind::File, false);
                    self.replace(ctx.start, ctx.cursor, &text);
                }
                None => {
                    let orig = self.buf.as_bytes()[ctx.start..ctx.cursor].to_vec();
                    let end = ctx.cursor;
                    self.menu = Some(Menu { ctx, items, sel: None, orig, end, rows: 1, top: 0 });
                }
            },
        }
        self.draw(cat, out);
    }

    /// Put `text` in place of `from..to`.
    fn replace(&mut self, from: usize, to: usize, text: &[u8]) {
        self.undo.before(&self.buf, Change::Other);
        self.buf.cut(from, to);
        if let Ok(s) = core::str::from_utf8(text) {
            self.buf.insert(s);
        }
    }

    /// Walk the menu to `sel` and put that entry in the line.
    fn select(&mut self, sel: usize) {
        let Some(m) = self.menu.as_mut() else { return };
        m.sel = Some(sel);
        let item = &m.items[sel];
        let text = replacement(&m.ctx, &item.name, item.kind, false);
        let (start, end) = (m.ctx.start, m.end);
        self.buf.cut(start, end);
        if let Ok(s) = core::str::from_utf8(&text) {
            self.buf.insert(s);
        }
        let cursor = self.buf.cursor();
        if let Some(m) = self.menu.as_mut() {
            m.end = cursor;
        }
    }

    /// A key while the menu is open. Returns the key for the line when it
    /// closes the menu and still has its own meaning.
    pub(super) fn menu_key(&mut self, k: Key, cat: &dyn Catalog, out: &mut Vec<u8>) -> Option<Key> {
        let Some(m) = self.menu.as_ref() else { return Some(k) };
        let n = m.items.len();
        let rows = m.rows.max(1);
        let sel = m.sel;
        let step = |by: isize| -> usize {
            match sel {
                None if by < 0 => n - 1,
                None => 0,
                Some(i) => (i as isize + by).rem_euclid(n as isize) as usize,
            }
        };
        match k {
            Key::Tab | Key::Down | Key::Ctrl(b'n') => self.select(step(1)),
            Key::BackTab | Key::Up | Key::Ctrl(b'p') => self.select(step(-1)),
            Key::Right if n > rows => self.select(step(rows as isize)),
            Key::Left if n > rows => self.select(step(-(rows as isize))),
            Key::Enter if sel.is_some() => {
                self.keep_selected();
            }
            Key::Escape | Key::Ctrl(b'g') => {
                if let Some(m) = self.menu.take() {
                    self.buf.cut(m.ctx.start, m.end);
                    if let Ok(s) = core::str::from_utf8(&m.orig) {
                        self.buf.insert(s);
                    }
                }
            }
            other => {
                self.menu_close();
                return Some(other);
            }
        }
        self.draw(cat, out);
        None
    }

    /// Keep the selected entry, finished as a whole word.
    fn keep_selected(&mut self) {
        let Some(m) = self.menu.take() else { return };
        let Some(i) = m.sel else { return };
        let item = &m.items[i];
        let text = replacement(&m.ctx, &item.name, item.kind, true);
        let mut before = self.buf.clone();
        before.cut(m.ctx.start, m.end);
        if let Ok(s) = core::str::from_utf8(&m.orig) {
            before.insert(s);
        }
        self.undo.before(&before, Change::Other);
        self.buf.cut(m.ctx.start, m.end);
        if let Ok(s) = core::str::from_utf8(&text) {
            self.buf.insert(s);
        }
    }

    /// Close the menu keeping what it put in.
    fn menu_close(&mut self) {
        if let Some(m) = self.menu.take() {
            if m.sel.is_some() {
                let mut before = self.buf.clone();
                before.cut(m.ctx.start, m.end);
                if let Ok(s) = core::str::from_utf8(&m.orig) {
                    before.insert(s);
                }
                self.undo.before(&before, Change::Other);
            }
        }
    }
}
