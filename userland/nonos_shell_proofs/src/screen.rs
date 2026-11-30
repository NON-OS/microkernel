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

//! A terminal, as far as the editor drives one: the screen its bytes draw,
//! so a proof can say what a person sees and where the cursor stands.
//!
//! It reads text (UTF-8, wide characters two cells, marks on the cell
//! before), carriage return, line feed, tab (to the next stop of eight), and the escapes the editor writes:
//! cursor up (`CSI n A`), cursor right (`CSI n C`), clear below (`CSI J`),
//! clear the row's rest (`CSI K`), home (`CSI H`), clear the screen
//! (`CSI 2J`), colours (`CSI ... m`) and the position request (`CSI 6n`).
//! It wraps as xterm does: a character written in the last column leaves
//! the cursor there until the next character, which starts the next row.
//! Anything else the editor writes is kept in `stray`, which every proof
//! expects empty: the editor must never send a byte a terminal would act on
//! in a way it did not mean.

use nonos_shell::edit::width::width;

pub struct Screen {
    pub cols: usize,
    pub rows: usize,
    /// Every row ever drawn, the first `top` scrolled off the screen.
    pub lines: Vec<Vec<String>>,
    pub top: usize,
    pub row: usize,
    pub col: usize,
    pending: bool,
    pub stray: Vec<String>,
    held: Vec<u8>,
    /// The colour last set, by its escape's parameters.
    pub sgr: String,
    /// The parameters in force where each cell was written.
    pub styles: Vec<Vec<String>>,
}

impl Screen {
    pub fn new(cols: usize, rows: usize) -> Self {
        Screen {
            cols,
            rows,
            lines: vec![vec![String::new(); cols]],
            top: 0,
            row: 0,
            col: 0,
            pending: false,
            stray: Vec::new(),
            held: Vec::new(),
            sgr: String::new(),
            styles: vec![vec![String::new(); cols]],
        }
    }

    fn ensure(&mut self, row: usize) {
        while self.lines.len() <= row {
            self.lines.push(vec![String::new(); self.cols]);
            self.styles.push(vec![String::new(); self.cols]);
        }
        if row >= self.top + self.rows {
            self.top = row + 1 - self.rows;
        }
    }

    fn down(&mut self) {
        self.row += 1;
        self.ensure(self.row);
    }

    fn put(&mut self, c: char) {
        let w = width(c);
        if w == 0 {
            let (r, col) = if self.pending {
                (self.row, self.col)
            } else {
                (self.row, self.col.saturating_sub(1))
            };
            self.lines[r][col].push(c);
            return;
        }
        if self.pending {
            self.pending = false;
            self.col = 0;
            self.down();
        }
        if self.col + w > self.cols {
            self.col = 0;
            self.down();
        }
        self.lines[self.row][self.col] = c.to_string();
        self.styles[self.row][self.col] = self.sgr.clone();
        if w == 2 && self.col + 1 < self.cols {
            self.lines[self.row][self.col + 1] = String::new();
        }
        self.col += w;
        if self.col >= self.cols {
            self.col = self.cols - 1;
            self.pending = true;
        }
    }

    pub fn feed(&mut self, bytes: &[u8]) {
        self.held.extend_from_slice(bytes);
        let all = std::mem::take(&mut self.held);
        let mut i = 0;
        while i < all.len() {
            let b = all[i];
            if b == 0x1b {
                let Some(n) = self.escape(&all[i..]) else {
                    self.held = all[i..].to_vec();
                    return;
                };
                i += n;
                continue;
            }
            match b {
                b'\r' => {
                    self.col = 0;
                    self.pending = false;
                }
                b'\n' => {
                    self.pending = false;
                    self.down();
                }
                b'\t' => {
                    self.col = ((self.col / 8 + 1) * 8).min(self.cols - 1);
                    self.pending = false;
                }
                0..=0x1f | 0x7f => self.stray.push(format!("control {b:#04x}")),
                _ => {
                    let len = match b {
                        0xC0..=0xDF => 2,
                        0xE0..=0xEF => 3,
                        0xF0..=0xF7 => 4,
                        _ => 1,
                    };
                    if i + len > all.len() {
                        self.held = all[i..].to_vec();
                        return;
                    }
                    match std::str::from_utf8(&all[i..i + len]) {
                        Ok(s) => s.chars().for_each(|c| self.put(c)),
                        Err(_) => self.stray.push(format!("not utf-8 {b:#04x}")),
                    }
                    i += len;
                    continue;
                }
            }
            i += 1;
        }
    }

    /// One escape at the start of `s`: how long it is, or None when it is
    /// not all here yet.
    fn escape(&mut self, s: &[u8]) -> Option<usize> {
        if s.len() < 2 {
            return None;
        }
        if s[1] != b'[' {
            self.stray.push(format!("escape {:?}", s[1] as char));
            return Some(2);
        }
        let end = s[2..].iter().position(|b| (0x40..=0x7e).contains(b))? + 2;
        let params = String::from_utf8_lossy(&s[2..end]).into_owned();
        let n = params.parse::<usize>().unwrap_or(1).max(1);
        match (s[end], params.as_str()) {
            (b'A', _) => {
                self.row = self.row.saturating_sub(n).max(self.top);
                self.pending = false;
            }
            (b'C', _) => {
                self.col = (self.col + n).min(self.cols - 1);
                self.pending = false;
            }
            (b'J', "") => {
                for c in self.col..self.cols {
                    self.lines[self.row][c].clear();
                }
                for r in self.row + 1..self.lines.len() {
                    self.lines[r].iter_mut().for_each(String::clear);
                }
            }
            (b'J', "2") => {
                for r in self.top..self.lines.len() {
                    self.lines[r].iter_mut().for_each(String::clear);
                }
            }
            (b'K', "") => {
                for c in self.col..self.cols {
                    self.lines[self.row][c].clear();
                }
            }
            (b'H', "") => {
                self.row = self.top;
                self.col = 0;
                self.pending = false;
            }
            (b'm', p) => self.sgr = p.to_string(),
            (b'n', "6") => {}
            _ => self.stray.push(format!("CSI {params}{}", s[end] as char)),
        }
        Some(end + 1)
    }

    /// Row `r` as text, trailing blanks dropped.
    pub fn text(&self, r: usize) -> String {
        let row: String = self.lines.get(r).map(|l| l.concat()).unwrap_or_default();
        row.trim_end().to_string()
    }

    /// The rows on the screen now, trailing blank rows dropped.
    pub fn shown(&self) -> Vec<String> {
        let mut out: Vec<String> = (self.top..self.lines.len()).map(|r| self.text(r)).collect();
        while out.last().is_some_and(|l| l.is_empty()) {
            out.pop();
        }
        out
    }

    /// Where the cursor is on the screen: row from the screen's top, column.
    pub fn cursor(&self) -> (usize, usize) {
        (self.row - self.top, self.col)
    }
}
