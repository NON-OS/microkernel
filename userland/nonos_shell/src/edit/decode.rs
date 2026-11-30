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

//! The bytes a terminal sends, read into keys.
//!
//! Every byte is consumed by exactly one rule, and nothing here grows without
//! bound: a control sequence is held to `MAX_CSI` bytes and the rest of an
//! over-long one is swallowed up to its final byte; a paste is held to
//! `MAX_PASTE` bytes and the rest dropped up to its end mark; a UTF-8
//! character is at most four bytes. A byte that cannot start or continue
//! anything (a stray continuation byte, an invalid lead) is dropped.
//!
//! An Escape on its own and the Escape that starts a sequence are the same
//! byte, so a lone Escape is held until `ESC_WAIT_MS` pass with nothing after
//! it; `tick` then gives it as the Escape key. A sequence left unfinished as
//! long is dropped, so a cut-off sequence cannot swallow the keys typed next.

use super::key::Key;
use alloc::vec::Vec;

/// The longest control sequence kept: parameters and intermediates.
pub const MAX_CSI: usize = 32;
/// The most pasted bytes kept from one paste.
pub const MAX_PASTE: usize = 16 * 1024;
/// How long a lone Escape, or an unfinished sequence, is held.
pub const ESC_WAIT_MS: u64 = 50;
/// The mark a terminal ends a bracketed paste with.
const PASTE_END: &[u8] = b"\x1b[201~";
/// The highest number a parameter is read as; more digits stay at it.
const PARAM_MAX: u16 = 9999;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum State {
    Ground,
    Esc,
    Csi,
    CsiSkip,
    Ss3,
    Paste,
    Utf8 { need: usize },
}

pub struct Decoder {
    state: State,
    held: Vec<u8>,
    paste: Vec<u8>,
    paste_cut: bool,
    end_seen: usize,
    since: u64,
}

impl Default for Decoder {
    fn default() -> Self {
        Decoder {
            state: State::Ground,
            held: Vec::new(),
            paste: Vec::new(),
            paste_cut: false,
            end_seen: 0,
            since: 0,
        }
    }
}

impl Decoder {
    /// Read `bytes`, received at `now` (ms), appending each key they finish.
    pub fn feed(&mut self, bytes: &[u8], now: u64, out: &mut Vec<Key>) {
        for &b in bytes {
            self.byte(b, now, out);
        }
    }

    /// Give a lone Escape held past `ESC_WAIT_MS`, and drop a sequence left
    /// unfinished as long. A paste waits for its end mark however long.
    pub fn tick(&mut self, now: u64, out: &mut Vec<Key>) {
        if now.saturating_sub(self.since) < ESC_WAIT_MS {
            return;
        }
        match self.state {
            State::Esc => {
                out.push(Key::Escape);
                self.state = State::Ground;
            }
            State::Csi | State::CsiSkip | State::Ss3 | State::Utf8 { .. } => {
                self.held.clear();
                self.state = State::Ground;
            }
            State::Ground | State::Paste => {}
        }
    }

    /// Whether a key may still come from bytes already read.
    pub fn pending(&self) -> bool {
        self.state != State::Ground
    }

    /// Whether a bracketed paste is being read.
    pub fn in_paste(&self) -> bool {
        self.state == State::Paste
    }

    fn byte(&mut self, b: u8, now: u64, out: &mut Vec<Key>) {
        match self.state {
            State::Ground => self.ground(b, now, out),
            State::Utf8 { need } => self.utf8(b, need, now, out),
            State::Esc => self.esc(b, now, out),
            State::Csi => self.csi(b, now, out),
            State::CsiSkip => self.csi_skip(b, now, out),
            State::Ss3 => self.ss3(b, now, out),
            State::Paste => self.paste_byte(b, out),
        }
    }

    fn ground(&mut self, b: u8, now: u64, out: &mut Vec<Key>) {
        let key = match b {
            0x1B => {
                self.state = State::Esc;
                self.since = now;
                return;
            }
            0x0D | 0x0A => Key::Enter,
            0x09 => Key::Tab,
            0x08 | 0x7F => Key::Backspace,
            0x00 => Key::Ctrl(b'@'),
            0x01..=0x1A => Key::Ctrl(b'a' + b - 1),
            0x1C => Key::Ctrl(b'\\'),
            0x1D => Key::Ctrl(b']'),
            0x1E => Key::Ctrl(b'^'),
            0x1F => Key::Ctrl(b'_'),
            0x20..=0x7E => Key::Char(b as char),
            0xC2..=0xF4 => {
                let need = match b {
                    0xC2..=0xDF => 1,
                    0xE0..=0xEF => 2,
                    _ => 3,
                };
                self.held.clear();
                self.held.push(b);
                self.state = State::Utf8 { need };
                self.since = now;
                return;
            }
            _ => return,
        };
        out.push(key);
    }

    fn utf8(&mut self, b: u8, need: usize, now: u64, out: &mut Vec<Key>) {
        if b & 0xC0 != 0x80 {
            self.held.clear();
            self.state = State::Ground;
            return self.ground(b, now, out);
        }
        self.held.push(b);
        if self.held.len() <= need {
            return;
        }
        if let Some(c) = core::str::from_utf8(&self.held).ok().and_then(|s| s.chars().next()) {
            out.push(Key::Char(c));
        }
        self.held.clear();
        self.state = State::Ground;
    }

    fn esc(&mut self, b: u8, now: u64, out: &mut Vec<Key>) {
        self.state = State::Ground;
        match b {
            b'[' => {
                self.held.clear();
                self.state = State::Csi;
                self.since = now;
            }
            b'O' => {
                self.state = State::Ss3;
                self.since = now;
            }
            0x7F | 0x08 => out.push(Key::AltBackspace),
            0x0D => out.push(Key::AltEnter),
            0x1B => {
                out.push(Key::Escape);
                self.state = State::Esc;
                self.since = now;
            }
            0x20..=0x7E => out.push(Key::Alt(b as char)),
            _ => {
                out.push(Key::Escape);
                self.ground(b, now, out);
            }
        }
    }

    fn csi(&mut self, b: u8, now: u64, out: &mut Vec<Key>) {
        match b {
            0x40..=0x7E => {
                self.state = State::Ground;
                match csi_key(&self.held, b) {
                    Csi::Key(k) => out.push(k),
                    Csi::PasteStart => {
                        self.paste.clear();
                        self.paste_cut = false;
                        self.end_seen = 0;
                        self.state = State::Paste;
                    }
                }
                self.held.clear();
            }
            0x20..=0x3F if self.held.len() >= MAX_CSI => {
                self.held.clear();
                self.state = State::CsiSkip;
            }
            0x20..=0x3F => self.held.push(b),
            0x1B => {
                self.held.clear();
                self.state = State::Esc;
                self.since = now;
            }
            _ => {
                self.held.clear();
                self.state = State::Ground;
                self.ground(b, now, out);
            }
        }
    }

    fn csi_skip(&mut self, b: u8, now: u64, out: &mut Vec<Key>) {
        match b {
            0x40..=0x7E => {
                self.state = State::Ground;
                out.push(Key::Unknown);
            }
            0x20..=0x3F => {}
            0x1B => {
                self.state = State::Esc;
                self.since = now;
            }
            _ => {
                self.state = State::Ground;
                self.ground(b, now, out);
            }
        }
    }

    fn ss3(&mut self, b: u8, now: u64, out: &mut Vec<Key>) {
        self.state = State::Ground;
        let key = match b {
            b'A' => Key::Up,
            b'B' => Key::Down,
            b'C' => Key::Right,
            b'D' => Key::Left,
            b'H' => Key::Home,
            b'F' => Key::End,
            b'M' => Key::Enter,
            b'P'..=b'S' => Key::F(b - b'P' + 1),
            0x20..=0x7E => Key::Unknown,
            _ => return self.ground(b, now, out),
        };
        out.push(key);
    }

    fn paste_byte(&mut self, b: u8, out: &mut Vec<Key>) {
        if b == PASTE_END[self.end_seen] {
            self.end_seen += 1;
            if self.end_seen == PASTE_END.len() {
                self.end_seen = 0;
                self.state = State::Ground;
                out.push(Key::Paste {
                    text: core::mem::take(&mut self.paste),
                    cut: core::mem::take(&mut self.paste_cut),
                });
            }
            return;
        }
        // The bytes that looked like the end mark were text after all.
        let seen = core::mem::take(&mut self.end_seen);
        for &b in &PASTE_END[..seen] {
            self.keep(b);
        }
        if b == PASTE_END[0] {
            self.end_seen = 1;
        } else {
            self.keep(b);
        }
    }

    fn keep(&mut self, b: u8) {
        if self.paste.len() < MAX_PASTE {
            self.paste.push(b);
        } else {
            self.paste_cut = true;
        }
    }
}

enum Csi {
    Key(Key),
    PasteStart,
}

/// Up to four numeric parameters; None when the sequence holds anything but
/// digits and `;` (a private or intermediate form the editor does not read).
fn params(held: &[u8]) -> Option<([u16; 4], usize)> {
    let mut p = [0u16; 4];
    let mut n = 0usize;
    if held.is_empty() {
        return Some((p, 0));
    }
    for part in held.split(|b| *b == b';') {
        if n == p.len() {
            return None;
        }
        let mut v: u16 = 0;
        for &d in part {
            if !d.is_ascii_digit() {
                return None;
            }
            v = v.saturating_mul(10).saturating_add((d - b'0') as u16).min(PARAM_MAX);
        }
        p[n] = v;
        n += 1;
    }
    Some((p, n))
}

fn csi_key(held: &[u8], fin: u8) -> Csi {
    let Some((p, n)) = params(held) else {
        return Csi::Key(Key::Unknown);
    };
    // xterm's modifier parameter: 1 plus shift 1, alt 2, ctrl 4.
    let mods = if n >= 2 { p[1].saturating_sub(1) } else { 0 };
    let word = mods & 0b110 != 0;
    let key = match fin {
        b'A' => Key::Up,
        b'B' => Key::Down,
        b'C' if word => Key::WordRight,
        b'D' if word => Key::WordLeft,
        b'C' => Key::Right,
        b'D' => Key::Left,
        b'H' => Key::Home,
        b'F' => Key::End,
        b'Z' => Key::BackTab,
        b'R' if n == 2 => Key::CursorReport { row: p[0], col: p[1] },
        b'~' => match p[0] {
            1 | 7 => Key::Home,
            2 => Key::Insert,
            3 => Key::Delete,
            4 | 8 => Key::End,
            5 => Key::PageUp,
            6 => Key::PageDown,
            11..=15 => Key::F((p[0] - 10) as u8),
            17..=21 => Key::F((p[0] - 11) as u8),
            23 | 24 => Key::F((p[0] - 12) as u8),
            200 if n == 1 => return Csi::PasteStart,
            _ => Key::Unknown,
        },
        _ => Key::Unknown,
    };
    Csi::Key(key)
}
