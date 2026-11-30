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

//! The editor: terminal bytes in, terminal bytes and finished lines out.
//!
//! A host owns one `Editor` for as long as its shell lives and drives it
//! with five calls:
//! - `read_line` when the shell is ready for a command: the prompt is drawn
//!   and any keys typed ahead are acted on;
//! - `feed` with every byte the terminal sends, and `tick` now and then, so
//!   a lone Escape and the encoding probe can time out;
//! - `resize` when the terminal's size changes;
//! - `print_above` for output that arrives while a line is being typed;
//! - `detach` and `attach` when the view goes away and comes back. Nothing
//!   is lost in between: the line, the cursor, the undo steps, a search or a
//!   menu, and output held while away (to `MAX_HELD` bytes, oldest dropped
//!   first, said in one line).
//!
//! Every call writes what the terminal must be sent to `out` and returns the
//! events the host acts on. The editor never writes a byte the host did not
//! ask for, and never writes a character of the line as a control.

use super::buffer::Buffer;
use super::catalog::{Catalog, Entry};
use super::complete::Ctx;
use super::decode::Decoder;
use super::history::History;
use super::key::Key;
use super::kill::KillRing;
use super::prompt::Prompt;
use super::style::Colour;
use super::undo::Undo;
use alloc::collections::VecDeque;
use alloc::vec::Vec;

/// The most keys held while no line is being read.
pub const MAX_TYPEAHEAD: usize = 512;
/// The most output held while detached.
pub const MAX_HELD: usize = 64 * 1024;
/// How long the encoding probe waits for the terminal's answer.
pub const PROBE_WAIT_MS: u64 = 750;
/// Said once when held output had to drop its oldest bytes.
const HELD_CUT: &[u8] = b"[earlier output dropped while away]";

/// What the terminal can show.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Caps {
    pub utf8: bool,
    pub colour: Colour,
    pub cols: u16,
    pub rows: u16,
}

impl Default for Caps {
    fn default() -> Self {
        Caps { utf8: false, colour: Colour::Mono, cols: 80, rows: 24 }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    /// A whole command, typed over one line or several, as one line.
    Line(Vec<u8>),
    /// Ctrl-C while no line was being read: for the running program.
    Interrupt,
    /// Ctrl-Z while no line was being read.
    Suspend,
    /// Ctrl-D while no line was being read: the end of the running
    /// program's input.
    EndOfInput,
    /// Ctrl-D on an empty line.
    Eof,
    /// The encoding probe finished: whether the terminal shows UTF-8.
    Probed { utf8: bool },
}

/// Walking through the history with Up and Down.
pub(super) struct Browse {
    /// The entry shown, as an index into the history.
    pub at: usize,
    /// What was typed when the walk began: entries must start with it.
    pub prefix: Vec<u8>,
    /// The line as it was, put back when Down walks past the newest.
    pub saved: Buffer,
}

/// A Ctrl-R search.
pub(super) struct Search {
    pub needle: Vec<u8>,
    /// The entry matched and where in it.
    pub hit: Option<(usize, usize)>,
    pub saved: Buffer,
}

/// The completion menu.
pub(super) struct Menu {
    pub ctx: Ctx,
    pub items: Vec<Entry>,
    pub sel: Option<usize>,
    /// The text the word held before the menu opened.
    pub orig: Vec<u8>,
    /// Where the inserted candidate ends.
    pub end: usize,
    /// Rows the menu's grid has, set when it is drawn.
    pub rows: usize,
    /// The first row shown.
    pub top: usize,
}

/// What the last key did, for the keys whose meaning depends on it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Last {
    Other,
    Kill,
    /// A yank put `start..end` in the line.
    Yank(usize, usize),
    /// Alt-. put `start..end` in, the last word of the entry `back`
    /// before the newest.
    Word(usize, usize, usize),
}

pub struct Editor {
    pub(super) caps: Caps,
    pub(super) dec: Decoder,
    pub(super) buf: Buffer,
    pub(super) hist: History,
    pub(super) kill: KillRing,
    pub(super) undo: Undo,
    pub(super) prompt: Prompt,
    /// Reading a line, or (`Some`) a secret after this label.
    pub(super) reading: bool,
    pub(super) secret: Option<Vec<u8>>,
    pub(super) attached: bool,
    pub(super) typeahead: VecDeque<Key>,
    pub(super) last: Last,
    pub(super) browse: Option<Browse>,
    pub(super) search: Option<Search>,
    pub(super) menu: Option<Menu>,
    pub(super) quoted: bool,
    /// The line's area is on the screen, the cursor this many rows below
    /// its top.
    pub(super) drawn: Option<usize>,
    pub(super) held: Vec<u8>,
    pub(super) held_cut: bool,
    /// The encoding probe was sent at this time and is waiting.
    pub(super) probe: Option<u64>,
}

impl Editor {
    pub fn new(caps: Caps) -> Self {
        Editor {
            caps,
            dec: Decoder::default(),
            buf: Buffer::default(),
            hist: History::default(),
            kill: KillRing::default(),
            undo: Undo::default(),
            prompt: Prompt::default(),
            reading: false,
            secret: None,
            attached: true,
            typeahead: VecDeque::new(),
            last: Last::Other,
            browse: None,
            search: None,
            menu: None,
            quoted: false,
            drawn: None,
            held: Vec::new(),
            held_cut: false,
            probe: None,
        }
    }

    pub fn caps(&self) -> Caps {
        self.caps
    }

    pub fn history(&self) -> &History {
        &self.hist
    }

    pub fn history_mut(&mut self) -> &mut History {
        &mut self.hist
    }

    /// The line as typed so far.
    pub fn line(&self) -> &[u8] {
        self.buf.as_bytes()
    }

    pub fn is_reading(&self) -> bool {
        self.reading
    }

    /// The cursor's row counted from the top of the area last drawn, or
    /// `None` when no area is on the screen. What is typed cannot move it:
    /// a line holding the prompt's own corner glyphs wraps like any other.
    pub fn area_row(&self) -> Option<usize> {
        self.drawn
    }

    pub fn set_prompt(&mut self, p: Prompt) {
        self.prompt = p;
    }

    /// Start reading a command: draw the prompt, then act on keys typed
    /// ahead.
    pub fn read_line(&mut self, cat: &dyn Catalog, out: &mut Vec<u8>) -> Vec<Event> {
        self.secret = None;
        self.begin(cat, out)
    }

    /// Start reading a secret after `label` (a passphrase): nothing typed is
    /// shown, suggested or kept in the history, and Ctrl-C gives it up.
    pub fn read_secret(
        &mut self,
        label: &[u8],
        cat: &dyn Catalog,
        out: &mut Vec<u8>,
    ) -> Vec<Event> {
        self.secret = Some(label.to_vec());
        self.begin(cat, out)
    }

    fn begin(&mut self, cat: &dyn Catalog, out: &mut Vec<u8>) -> Vec<Event> {
        self.reading = true;
        self.buf = Buffer::default();
        self.undo.clear();
        self.last = Last::Other;
        self.browse = None;
        self.search = None;
        self.menu = None;
        self.quoted = false;
        self.drawn = None;
        if self.attached {
            self.mark_unended_output(out);
            self.draw(cat, out);
        }
        let mut events = Vec::new();
        while self.reading {
            let Some(k) = self.typeahead.pop_front() else { break };
            self.key(k, cat, out, &mut events);
        }
        events
    }

    /// Mark output that did not end its line, then start the prompt on a
    /// fresh one: a reverse `%` fills the row and wraps only when the cursor
    /// was not at the start of a line.
    fn mark_unended_output(&mut self, out: &mut Vec<u8>) {
        let cols = self.cols();
        out.extend_from_slice(b"\x1b[0;7m%\x1b[0m");
        out.extend(core::iter::repeat_n(b' ', cols.saturating_sub(1)));
        out.extend_from_slice(b"\r\x1b[K");
    }

    pub(super) fn cols(&self) -> usize {
        match self.caps.cols {
            0 => super::paint::DEFAULT_COLS,
            n => n as usize,
        }
    }

    /// Act on bytes from the terminal, received at `now` (ms).
    pub fn feed(
        &mut self,
        bytes: &[u8],
        now: u64,
        cat: &dyn Catalog,
        out: &mut Vec<u8>,
    ) -> Vec<Event> {
        let mut keys = Vec::new();
        self.dec.feed(bytes, now, &mut keys);
        self.act(keys, cat, out)
    }

    /// Let time pass: a lone Escape becomes a key, an unfinished sequence
    /// is dropped, and an unanswered probe settles on ASCII.
    pub fn tick(&mut self, now: u64, cat: &dyn Catalog, out: &mut Vec<u8>) -> Vec<Event> {
        let mut keys = Vec::new();
        self.dec.tick(now, &mut keys);
        let mut events = self.act(keys, cat, out);
        if let Some(sent) = self.probe {
            if now.saturating_sub(sent) >= PROBE_WAIT_MS {
                self.probe = None;
                self.caps.utf8 = false;
                out.extend_from_slice(b"\r\x1b[K");
                events.push(Event::Probed { utf8: false });
            }
        }
        events
    }

    fn act(&mut self, keys: Vec<Key>, cat: &dyn Catalog, out: &mut Vec<u8>) -> Vec<Event> {
        let mut events = Vec::new();
        for k in keys {
            if let Key::CursorReport { col, .. } = k {
                // Only the answer to a probe this editor sent is read; any
                // other is dropped, never typed.
                if self.probe.take().is_some() {
                    let utf8 = col == 2;
                    self.caps.utf8 = utf8;
                    out.extend_from_slice(b"\r\x1b[K");
                    events.push(Event::Probed { utf8 });
                }
                continue;
            }
            if self.reading {
                self.key(k, cat, out, &mut events);
            } else {
                self.ahead(k, &mut events);
            }
        }
        events
    }

    /// A key while no line is read: Ctrl-C, Ctrl-Z and Ctrl-D go to the
    /// host at once, for the running program (Ctrl-C also drops what was
    /// typed ahead, as a terminal's interrupt does); anything else waits for
    /// the next prompt.
    fn ahead(&mut self, k: Key, events: &mut Vec<Event>) {
        match k {
            Key::Ctrl(b'c') => {
                self.typeahead.clear();
                events.push(Event::Interrupt);
            }
            Key::Ctrl(b'z') => events.push(Event::Suspend),
            Key::Ctrl(b'd') => events.push(Event::EndOfInput),
            k if self.typeahead.len() < MAX_TYPEAHEAD => self.typeahead.push_back(k),
            _ => {}
        }
    }

    /// Ask the terminal whether it shows UTF-8: write `Ø` at the start of
    /// the row and ask where the cursor went. One column on means UTF-8.
    /// The answer comes back through `feed` as `Event::Probed`; with no
    /// answer in `PROBE_WAIT_MS`, `tick` settles on ASCII. Call it before
    /// the first prompt.
    pub fn probe_encoding(&mut self, now: u64, out: &mut Vec<u8>) {
        self.probe = Some(now);
        out.extend_from_slice("\r\u{D8}\x1b[6n".as_bytes());
    }

    pub fn resize(&mut self, cols: u16, rows: u16, cat: &dyn Catalog, out: &mut Vec<u8>) {
        self.caps.cols = cols;
        self.caps.rows = rows;
        if self.attached && self.reading {
            if let Some(row) = self.drawn {
                // Back to the area's top as it was drawn, then clear all below.
                // A terminal that rewraps its rows on a resize may leave part
                // of the old area above; the area itself is drawn whole.
                out.extend_from_slice(b"\r");
                up(out, row);
                out.extend_from_slice(b"\x1b[J");
                self.drawn = None;
            }
            self.draw(cat, out);
        }
    }

    /// The view went away: nothing is drawn until `attach`. The area last
    /// drawn is remembered, to be cleared when the view comes back.
    pub fn detach(&mut self) {
        self.attached = false;
    }

    /// The view came back at this size: output held meanwhile is written,
    /// then the line as it was.
    pub fn attach(&mut self, cols: u16, rows: u16, cat: &dyn Catalog, out: &mut Vec<u8>) {
        self.attached = true;
        self.caps.cols = cols;
        self.caps.rows = rows;
        // The line's area as it was left is cleared, so what came meanwhile
        // starts on a row of its own and the line is drawn once, below it.
        if let Some(row) = self.drawn.take() {
            out.extend_from_slice(b"\r");
            up(out, row);
            out.extend_from_slice(b"\x1b[J");
        }
        if core::mem::take(&mut self.held_cut) {
            out.extend_from_slice(HELD_CUT);
            out.extend_from_slice(b"\r\n");
        }
        let held = core::mem::take(&mut self.held);
        out.extend_from_slice(&held);
        if !held.is_empty() && !held.ends_with(b"\n") {
            out.extend_from_slice(b"\r\n");
        }
        if self.reading {
            self.draw(cat, out);
        }
    }

    /// Write `bytes` above the line being typed, which is drawn again below
    /// them. While detached they are held instead.
    pub fn print_above(&mut self, bytes: &[u8], cat: &dyn Catalog, out: &mut Vec<u8>) {
        if !self.attached {
            self.held.extend_from_slice(bytes);
            if self.held.len() > MAX_HELD {
                let drop = self.held.len() - MAX_HELD;
                self.held.drain(..drop);
                self.held_cut = true;
            }
            return;
        }
        if let Some(row) = self.drawn.take() {
            out.extend_from_slice(b"\r");
            up(out, row);
            out.extend_from_slice(b"\x1b[J");
        }
        out.extend_from_slice(bytes);
        if self.reading {
            if !bytes.is_empty() && !bytes.ends_with(b"\n") {
                out.extend_from_slice(b"\r\n");
            }
            self.draw(cat, out);
        }
    }
}

/// Move the cursor up `n` rows.
pub(super) fn up(out: &mut Vec<u8>, n: usize) {
    if n > 0 {
        out.extend_from_slice(b"\x1b[");
        let mut buf = [0u8; 20];
        let len = crate::util::format_u64(n as u64, &mut buf);
        out.extend_from_slice(&buf[..len]);
        out.push(b'A');
    }
}

/// Move the cursor right `n` columns.
pub(super) fn right(out: &mut Vec<u8>, n: usize) {
    if n > 0 {
        out.extend_from_slice(b"\x1b[");
        let mut buf = [0u8; 20];
        let len = crate::util::format_u64(n as u64, &mut buf);
        out.extend_from_slice(&buf[..len]);
        out.push(b'C');
    }
}
