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

//! What each key does while a line is read. The bindings are the ones a
//! shell user's hands already know (Emacs style, as bash, zsh and fish bind
//! them):
//!
//! | Key | Does |
//! |---|---|
//! | Left, Ctrl-B / Right, Ctrl-F | a character back / on; at the end, Right, Ctrl-F, End and Ctrl-E take the suggestion |
//! | Alt-B, Ctrl-Left / Alt-F, Ctrl-Right | a word back / on; Alt-F at the end takes one word of the suggestion |
//! | Home, Ctrl-A / End, Ctrl-E | the start / end of the text line |
//! | Up, Ctrl-P / Down, Ctrl-N | a text line up or down, else the history entries that start with what was typed |
//! | Alt-< / Alt-> | the oldest / the newest history entry |
//! | Backspace, Ctrl-H / Delete, Ctrl-D | delete before / under the cursor; Ctrl-D on an empty line ends the input |
//! | Ctrl-W, Alt-Backspace / Alt-D | cut the word before / after |
//! | Ctrl-U / Ctrl-K | cut to the start / the end of the text line |
//! | Ctrl-Y / Alt-Y | put back the last cut / cycle to the cut before |
//! | Alt-. | put in the last word of the previous command; again for the one before |
//! | Ctrl-T | swap the characters around the cursor |
//! | Alt-U / Alt-L / Alt-C | the word to capitals / small letters / a capital first |
//! | Ctrl-_ / Alt-/ | undo / redo |
//! | Tab / Shift-Tab | complete; again to walk the menu, Shift-Tab back |
//! | Ctrl-R | search the history; again for an older match, Ctrl-S newer |
//! | Enter | run the command when it is whole, else start a new line |
//! | Alt-Enter | start a new line whatever the command holds |
//! | Ctrl-V | put the next key in as it is |
//! | Ctrl-L | clear the screen |
//! | Ctrl-C | give up the line |
//! | Escape, Ctrl-G | close the menu or the search |

use super::buffer::is_word;
use super::catalog::Catalog;
use super::editor::{Browse, Editor, Event, Last};
use super::history::keeps;
use super::join::{join, whole, Whole};
use super::key::Key;
use super::undo::Change;
use alloc::vec::Vec;

impl Editor {
    pub(super) fn key(
        &mut self,
        k: Key,
        cat: &dyn Catalog,
        out: &mut Vec<u8>,
        ev: &mut Vec<Event>,
    ) {
        if self.quoted {
            self.quoted = false;
            if let Some(c) = literal(&k) {
                self.insert_char(c);
            }
            return self.draw(cat, out);
        }
        if self.secret.is_some() {
            return self.secret_key(k, cat, out, ev);
        }
        if self.search.is_some() {
            return self.search_key(k, cat, out, ev);
        }
        let k = match self.menu.is_some() {
            true => match self.menu_key(k, cat, out) {
                Some(k) => k,
                None => return,
            },
            false => k,
        };
        let last = core::mem::replace(&mut self.last, Last::Other);
        if !matches!(k, Key::Up | Key::Down | Key::Ctrl(b'p') | Key::Ctrl(b'n')) {
            self.browse = None;
        }
        match k {
            Key::Char(c) => self.insert_char(c),
            Key::Paste { text, .. } => self.paste(&text),
            Key::Enter => return self.enter(cat, out, ev),
            Key::AltEnter => self.insert_str("\n", Change::Other),
            Key::Tab => return self.tab(cat, out),
            Key::Left | Key::Ctrl(b'b') => self.moved(|b| b.left()),
            Key::Right | Key::Ctrl(b'f') => self.right_or_take(false),
            Key::End | Key::Ctrl(b'e') => self.right_or_take(true),
            Key::Home | Key::Ctrl(b'a') => self.moved(|b| b.home()),
            Key::WordLeft | Key::Alt('b') => self.moved(|b| b.word_left()),
            Key::WordRight | Key::Alt('f') => self.word_right_or_take(),
            Key::Up | Key::Ctrl(b'p') => self.up(),
            Key::Down | Key::Ctrl(b'n') => self.down(),
            Key::Alt('<') => self.history_at(0),
            Key::Alt('>') => self.history_newest(),
            Key::Backspace => self.edit(|b| {
                let to = b.cursor();
                let from = b.prev_stop(to);
                b.cut(from, to);
            }),
            Key::Delete => self.delete_forward(),
            Key::Ctrl(b'd') if self.buf.is_empty() => return self.eof(cat, out, ev),
            Key::Ctrl(b'd') => self.delete_forward(),
            Key::Ctrl(b'w') => self.cut_back(last, |b| b.big_word_start(b.cursor())),
            Key::AltBackspace => self.cut_back(last, |b| b.word_start(b.cursor())),
            Key::Alt('d') => self.cut_forward(last, |b| b.word_end(b.cursor())),
            Key::Ctrl(b'u') => self.cut_back(last, |b| b.line_start()),
            Key::Ctrl(b'k') => self.cut_forward(last, |b| b.line_end()),
            Key::Ctrl(b'y') => self.yank(),
            Key::Alt('y') => self.yank_pop(last),
            Key::Alt('.') => self.last_word(last),
            Key::Ctrl(b't') => self.edit(|b| {
                b.transpose();
            }),
            Key::Alt('u') => self.edit(|b| {
                b.case_word(true, false);
            }),
            Key::Alt('l') => self.edit(|b| {
                b.case_word(false, true);
            }),
            Key::Alt('c') => self.edit(|b| {
                b.case_word(false, false);
            }),
            Key::Ctrl(b'_') => {
                self.undo.undo(&mut self.buf);
            }
            Key::Alt('/') => {
                self.undo.redo(&mut self.buf);
            }
            Key::Ctrl(b'r') => self.search_begin(),
            Key::Ctrl(b'v') => self.quoted = true,
            Key::Ctrl(b'l') => {
                out.extend_from_slice(b"\x1b[H\x1b[2J");
                self.drawn = None;
            }
            Key::Ctrl(b'c') => return self.interrupt(cat, out, ev),
            _ => return,
        }
        self.draw(cat, out);
    }

    /// Typed text goes in; a secret is never suggested, completed or kept.
    pub(super) fn insert_char(&mut self, c: char) {
        let change = if is_word(c) { Change::Typed } else { Change::Other };
        let mut b = [0u8; 4];
        self.insert_str(c.encode_utf8(&mut b), change);
    }

    pub(super) fn insert_str(&mut self, s: &str, change: Change) {
        self.undo.before(&self.buf, change);
        self.buf.insert(s);
    }

    /// Pasted text goes in as it is, line ends included, `\r\n` and `\r`
    /// read as a line end; it runs only when Enter is pressed after it.
    fn paste(&mut self, text: &[u8]) {
        let mut s = alloc::string::String::new();
        super::paint::chars_of(text, |c| s.push(c));
        let s = s.replace("\r\n", "\n").replace('\r', "\n");
        self.insert_str(&s, Change::Other);
    }

    fn moved(&mut self, f: impl FnOnce(&mut super::buffer::Buffer) -> bool) {
        self.undo.settle();
        f(&mut self.buf);
    }

    fn edit(&mut self, f: impl FnOnce(&mut super::buffer::Buffer)) {
        let before = self.buf.clone();
        let mut after = self.buf.clone();
        f(&mut after);
        if after != before {
            self.undo.before(&before, Change::Other);
            self.buf = after;
        }
    }

    fn delete_forward(&mut self) {
        self.edit(|b| {
            let from = b.cursor();
            let to = b.next_stop(from);
            b.cut(from, to);
        });
    }

    /// The suggestion's text, when one is shown.
    pub(super) fn suggestion(&self) -> Option<&[u8]> {
        if self.secret.is_some()
            || self.search.is_some()
            || self.menu.is_some()
            || !self.buf.at_end()
        {
            return None;
        }
        self.hist.suggest(self.buf.as_bytes())
    }

    fn take(&mut self, part: Vec<u8>) {
        if let Ok(s) = core::str::from_utf8(&part) {
            self.insert_str(s, Change::Other);
        }
    }

    fn right_or_take(&mut self, to_end: bool) {
        if let Some(rest) = self.suggestion().map(|s| s.to_vec()) {
            return self.take(rest);
        }
        match to_end {
            true => self.moved(|b| b.end()),
            false => self.moved(|b| b.right()),
        }
    }

    fn word_right_or_take(&mut self) {
        if let Some(rest) = self.suggestion().map(|s| s.to_vec()) {
            let mut probe = super::buffer::Buffer::default();
            if let Ok(s) = core::str::from_utf8(&rest) {
                probe.set(s);
            }
            let end = probe.word_end(0);
            return self.take(rest[..end].to_vec());
        }
        self.moved(|b| b.word_right());
    }

    fn show_entry(&mut self, i: usize) {
        let entry = self.hist.get(i).map(|e| e.to_vec()).unwrap_or_default();
        self.buf.set(core::str::from_utf8(&entry).unwrap_or(""));
        self.undo.clear();
    }

    fn up(&mut self) {
        if self.browse.is_none() && self.buf.line_up() {
            return;
        }
        let (prefix, before) = match &self.browse {
            Some(b) => (b.prefix.clone(), b.at),
            None => (self.buf.as_bytes().to_vec(), self.hist.len()),
        };
        let shown = self.buf.as_bytes().to_vec();
        let Some(i) = self.hist.older_with(&prefix, before, &shown) else {
            return;
        };
        if self.browse.is_none() {
            self.browse = Some(Browse { at: i, prefix, saved: self.buf.clone() });
        }
        if let Some(b) = self.browse.as_mut() {
            b.at = i;
        }
        self.show_entry(i);
    }

    fn down(&mut self) {
        if self.browse.is_none() {
            self.buf.line_down();
            return;
        }
        let Some(b) = &self.browse else { return };
        let shown = self.buf.as_bytes().to_vec();
        match self.hist.newer_with(&b.prefix, b.at, &shown) {
            Some(i) => {
                if let Some(b) = self.browse.as_mut() {
                    b.at = i;
                }
                self.show_entry(i);
            }
            None => {
                if let Some(b) = self.browse.take() {
                    self.buf = b.saved;
                }
            }
        }
    }

    fn history_at(&mut self, i: usize) {
        if i >= self.hist.len() {
            return;
        }
        if self.browse.is_none() {
            self.browse = Some(Browse { at: i, prefix: Vec::new(), saved: self.buf.clone() });
        }
        if let Some(b) = self.browse.as_mut() {
            b.at = i;
            b.prefix.clear();
        }
        self.show_entry(i);
    }

    fn history_newest(&mut self) {
        if let Some(b) = self.browse.take() {
            self.buf = b.saved;
        }
    }

    fn cut_back(&mut self, last: Last, from: impl FnOnce(&super::buffer::Buffer) -> usize) {
        let to = self.buf.cursor();
        let start = from(&self.buf);
        if start == to {
            self.last = last;
            return;
        }
        self.undo.before(&self.buf, Change::Other);
        let gone = self.buf.cut(start, to);
        self.kill.kill(&gone, last == Last::Kill, true);
        self.last = Last::Kill;
    }

    fn cut_forward(&mut self, last: Last, to: impl FnOnce(&super::buffer::Buffer) -> usize) {
        let from = self.buf.cursor();
        let end = to(&self.buf);
        if end == from {
            self.last = last;
            return;
        }
        self.undo.before(&self.buf, Change::Other);
        let gone = self.buf.cut(from, end);
        self.kill.kill(&gone, last == Last::Kill, false);
        self.last = Last::Kill;
    }

    fn yank(&mut self) {
        let Some(text) = self.kill.yank().map(|t| t.to_vec()) else { return };
        let start = self.buf.cursor();
        self.take(text);
        self.last = Last::Yank(start, self.buf.cursor());
    }

    fn yank_pop(&mut self, last: Last) {
        let Last::Yank(start, end) = last else { return };
        let Some(text) = self.kill.rotate().map(|t| t.to_vec()) else { return };
        self.undo.before(&self.buf, Change::Other);
        self.buf.cut(start, end);
        if let Ok(s) = core::str::from_utf8(&text) {
            self.buf.insert(s);
        }
        self.last = Last::Yank(start, self.buf.cursor());
    }

    fn last_word(&mut self, last: Last) {
        let (start, back) = match last {
            Last::Word(start, end, back) => {
                if self.hist.last_word(back + 1).is_none() {
                    self.last = last;
                    return;
                }
                self.undo.before(&self.buf, Change::Other);
                self.buf.cut(start, end);
                (start, back + 1)
            }
            _ => {
                self.undo.before(&self.buf, Change::Other);
                (self.buf.cursor(), 0)
            }
        };
        let Some(word) = self.hist.last_word(back).map(|w| w.to_vec()) else { return };
        if let Ok(s) = core::str::from_utf8(&word) {
            self.buf.insert(s);
        }
        self.last = Last::Word(start, self.buf.cursor(), back);
    }

    fn enter(&mut self, cat: &dyn Catalog, out: &mut Vec<u8>, ev: &mut Vec<Event>) {
        if self.secret.is_none() && whole(self.buf.as_bytes()) != Whole::Yes {
            self.insert_str("\n", Change::Other);
            return self.draw(cat, out);
        }
        self.finish(cat, out, b"");
        let text = self.buf.as_bytes().to_vec();
        let line = match self.secret.take() {
            Some(_) => {
                self.forget_secret();
                text
            }
            None => {
                if keeps(&text) {
                    self.hist.add(&text);
                }
                join(&text)
            }
        };
        ev.push(Event::Line(line));
    }

    fn eof(&mut self, cat: &dyn Catalog, out: &mut Vec<u8>, ev: &mut Vec<Event>) {
        self.finish(cat, out, b"");
        self.secret = None;
        ev.push(Event::Eof);
    }

    /// Ctrl-C: the line is left on the screen marked `^C` and a fresh one
    /// begins; for a secret, the read is given up.
    fn interrupt(&mut self, cat: &dyn Catalog, out: &mut Vec<u8>, ev: &mut Vec<Event>) {
        self.finish(cat, out, b"^C");
        if self.secret.take().is_some() {
            ev.push(Event::Interrupt);
            return;
        }
        let more = self.read_line(cat, out);
        ev.extend(more);
    }

    /// A key while a secret is read: only typing, deleting and moving along
    /// the line, so no part of a secret reaches the history, the cuts, the
    /// undo steps, a completion or a search.
    fn secret_key(&mut self, k: Key, cat: &dyn Catalog, out: &mut Vec<u8>, ev: &mut Vec<Event>) {
        match k {
            Key::Char(c) => {
                let mut b = [0u8; 4];
                self.buf.insert(c.encode_utf8(&mut b));
            }
            Key::Paste { text, .. } => {
                let mut s = alloc::string::String::new();
                super::paint::chars_of(&text, |c| s.push(c));
                if let Some(first) = s.split(['\r', '\n']).next() {
                    self.buf.insert(first);
                }
            }
            Key::Backspace => {
                let to = self.buf.cursor();
                let from = self.buf.prev_stop(to);
                self.buf.cut(from, to);
            }
            Key::Delete => {
                let from = self.buf.cursor();
                let to = self.buf.next_stop(from);
                self.buf.cut(from, to);
            }
            Key::Ctrl(b'u') => {
                let to = self.buf.cursor();
                self.buf.cut(0, to);
            }
            Key::Left | Key::Ctrl(b'b') => {
                self.buf.left();
            }
            Key::Right | Key::Ctrl(b'f') => {
                self.buf.right();
            }
            Key::Home | Key::Ctrl(b'a') => {
                self.buf.home();
            }
            Key::End | Key::Ctrl(b'e') => {
                self.buf.end();
            }
            Key::Enter => return self.enter(cat, out, ev),
            Key::Ctrl(b'd') if self.buf.is_empty() => {
                self.forget_secret();
                return self.eof(cat, out, ev);
            }
            Key::Ctrl(b'c') => {
                self.forget_secret();
                return self.interrupt(cat, out, ev);
            }
            _ => return,
        }
        self.draw(cat, out);
    }

    /// Nothing of a secret stays once it is read or given up.
    fn forget_secret(&mut self) {
        self.buf = super::buffer::Buffer::default();
        self.undo.clear();
    }

    /// Draw the line for the last time, with `mark` after it, and leave the
    /// cursor on a fresh row below it.
    pub(super) fn finish(&mut self, cat: &dyn Catalog, out: &mut Vec<u8>, mark: &[u8]) {
        self.menu = None;
        self.search = None;
        self.browse = None;
        self.reading = false;
        if self.attached {
            self.draw_final(cat, out, mark);
        }
    }
}

/// The character Ctrl-V puts in for `k`.
fn literal(k: &Key) -> Option<char> {
    Some(match k {
        Key::Char(c) => *c,
        Key::Ctrl(b'@') => '\0',
        Key::Ctrl(c @ b'a'..=b'z') => (c - b'a' + 1) as char,
        Key::Ctrl(b'\\') => '\x1c',
        Key::Ctrl(b']') => '\x1d',
        Key::Ctrl(b'^') => '\x1e',
        Key::Ctrl(b'_') => '\x1f',
        Key::Enter => '\r',
        Key::Tab => '\t',
        Key::Escape => '\x1b',
        Key::Backspace => '\x7f',
        _ => return None,
    })
}
