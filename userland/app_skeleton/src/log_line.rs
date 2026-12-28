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

//! One line for the log of the kernel, `[AREA] what happened`, the line a failure
//! on the desktop leaves beside what it says on screen. MkDebug writes it to
//! the serial console, and the kernel keeps the last lines of the console in
//! memory, where the Terminal `log AREA` reads them on a laptop with no
//! serial port. Built on the stack, so it can be said when the heap could
//! not be had; pure but for `say`, so the host proofs hold the line.
//!
//! The line is one line: a byte that would break it (a newline, any control
//! byte) is written as a space. It is cut to `LINE_MAX`, never in the middle
//! of a character, and always ends in its newline. Only a capsule that holds
//! Debug is heard (a kernel built with capsule-serial-debug grants it to
//! those whose manifest asks); for any other the kernel refuses the line and
//! `say` reports that it was not written.

use nonos_libc::slice::bytes::debug_line;

/// Longest line, newline included; MkDebug takes at most 256 bytes.
pub const LINE_MAX: usize = 200;

/// A log line being built: `Line::new(b"LAUNCH").text(b"...").num(rc)`.
pub struct Line {
    buf: [u8; LINE_MAX],
    /* Bytes before the newline, which is always at `buf[len]`. */
    len: usize,
}

impl Line {
    /// `[AREA] `, the tag `log AREA` finds the line by.
    pub fn new(area: &[u8]) -> Self {
        let mut line = Line { buf: [0; LINE_MAX], len: 0 };
        line.buf[0] = b'\n';
        line.push(b"[");
        line.push(area);
        line.push(b"] ");
        line
    }

    /// `text`, with any byte that would end the line written as a space.
    pub fn text(mut self, text: &[u8]) -> Self {
        self.push(text);
        self
    }

    /// `v` in decimal.
    pub fn num(mut self, v: i64) -> Self {
        let mut digits = [0u8; 20];
        let mut i = digits.len();
        let mut n = v.unsigned_abs();
        loop {
            i -= 1;
            digits[i] = b'0' + (n % 10) as u8;
            n /= 10;
            if n == 0 {
                break;
            }
        }
        if v < 0 {
            self.push(b"-");
        }
        self.push(&digits[i..]);
        self
    }

    /// The whole line, its newline included.
    pub fn bytes(&self) -> &[u8] {
        &self.buf[..self.len + 1]
    }

    fn push(&mut self, text: &[u8]) {
        let room = LINE_MAX - 1 - self.len;
        let mut take = text.len().min(room);
        if take < text.len() {
            /* Cut on a character: back off the bytes of one cut in two. */
            while take > 0 && text[take] & 0xC0 == 0x80 {
                take -= 1;
            }
        }
        for (slot, &b) in self.buf[self.len..self.len + take].iter_mut().zip(&text[..take]) {
            *slot = if b < 0x20 || b == 0x7F { b' ' } else { b };
        }
        self.len += take;
        self.buf[self.len] = b'\n';
    }
}

/// `[APP] <title>: <what> refused: errno <n>`: the kernel refused a step an
/// the window needs of app, with the error it answered (a syscall negative
/// answer said as its errno), so the log has the cause beside the APP-FAIL
/// that follows.
pub fn refused(title: &[u8], what: &[u8], answer: i64) -> Line {
    let line = Line::new(b"APP").text(title).text(b": ").text(what);
    line.text(b" refused: errno ").num(answer.saturating_abs())
}

/// `[APP] <title>: first frame at <w>x<h>`: the window of the app is up with its
/// first frame drawn, the line a gate waits for before it shoots the app.
pub fn shown(title: &[u8], (w, h): (u32, u32)) -> Line {
    let line = Line::new(b"APP").text(title).text(b": first frame at ");
    line.num(i64::from(w)).text(b"x").num(i64::from(h))
}

/// `[APP] <title>: asked to open`: the desktop shell's focus frame reached
/// the app, before it opens its window. With the window line and the first
/// frame line it splits the time an open takes into the launch, the window
/// and the paint, each as the serial log stamps it.
pub fn asked(title: &[u8]) -> Line {
    Line::new(b"APP").text(title).text(b": asked to open")
}

/// `[APP] <title>: window raised`: the desktop shell raised the window the app
/// already has open, as the Terminal's chord or a dock icon does, in place of
/// opening another; no open line follows.
pub fn raised(title: &[u8]) -> Line {
    Line::new(b"APP").text(title).text(b": window raised")
}

/// `[APP] <title>: window open at <w>x<h>`: the window manager placed it and
/// its scene is in, before the first paint.
pub fn window_open(title: &[u8], (w, h): (u32, u32)) -> Line {
    let line = Line::new(b"APP").text(title).text(b": window open at ");
    line.num(i64::from(w)).text(b"x").num(i64::from(h))
}

/// Write `line` to the log of the kernel; false when the kernel refused it (the
/// caller holds no Debug), the one case it is not there for `log` to find.
pub fn say(line: &Line) -> bool {
    let bytes = line.bytes();
    debug_line(bytes) >= 0
}
