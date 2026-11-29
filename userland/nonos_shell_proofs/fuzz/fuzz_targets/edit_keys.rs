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

#![no_main]

//! The editor driven by any run of terminal bytes, time, resizes, output
//! from above, detaching and attaching, drawn on a terminal model. Whatever
//! comes, it never panics, never writes a byte the terminal model does not
//! expect from it, keeps the line valid UTF-8 within its bound, and keeps
//! the cursor on the screen.

use libfuzzer_sys::fuzz_target;
use nonos_shell::edit::buffer::MAX_BUF;
use nonos_shell::edit::Event;
use nonos_shell_proofs::edit_kit::Term;

fuzz_target!(|data: &[u8]| {
    let mut t = Term::new(40, 12);
    t.read();
    let mut attached = true;
    let mut i = 0;
    while i < data.len() {
        let op = data[i];
        i += 1;
        let n = usize::from(op >> 3) + 1;
        let arg = &data[i..(i + n).min(data.len())];
        match op & 7 {
            0..=3 => {
                t.send(arg);
                i += arg.len();
            }
            4 => {
                t.wait(u64::from(op >> 3) * 10);
            }
            5 => {
                let cols = u16::from(arg.first().copied().unwrap_or(40)).clamp(1, 200);
                let rows = u16::from(arg.get(1).copied().unwrap_or(12)).clamp(1, 100);
                t.resize(cols, rows);
                i += arg.len().min(2);
            }
            6 => {
                // Output from above is the host's, written as it is by
                // design; here it is plain text, so the model checks the
                // editor's own bytes around it.
                let text: Vec<u8> =
                    arg.iter().map(|b| if b % 16 == 0 { b'\n' } else { b'a' + b % 26 }).collect();
                t.above(&text);
                i += arg.len();
            }
            _ => {
                if op & 0x08 != 0 {
                    t.ed.detach();
                    attached = false;
                } else {
                    attached = true;
                    let (cols, rows) = (t.screen.cols as u16, t.screen.rows as u16);
                    let mut out = Vec::new();
                    t.ed.attach(cols, rows, &t.cat, &mut out);
                    t.screen.feed(&out);
                }
            }
        }
        let ended =
            t.events.iter().any(|e| matches!(e, Event::Line(_) | Event::Eof | Event::Interrupt));
        t.events.clear();
        if ended && !t.ed.is_reading() {
            t.read();
        }
        assert!(t.screen.stray.is_empty(), "{:?}", t.screen.stray);
        assert!(std::str::from_utf8(t.ed.line()).is_ok());
        assert!(t.ed.line().len() <= MAX_BUF);
        assert!(t.screen.col < t.screen.cols);
        if attached && t.ed.is_reading() {
            // The area being edited starts with the prompt, found from where
            // the editor says the cursor is inside the area, not by searching
            // the screen: a typed line can hold the prompt's own corner glyphs
            // and wrap them to the start of a row. On a screen narrower than
            // the prompt its first line wraps too, so its second line (`╰`)
            // is looked for between the area's top and the cursor.
            if let Some(below) = t.ed.area_row() {
                assert!(t.screen.row >= below, "cursor above the area");
                let top = t.screen.row - below;
                assert!(t.screen.text(top).starts_with('╭'), "{:?}", t.screen.shown());
                assert!(
                    (top..=t.screen.row).any(|r| t.screen.text(r).starts_with('╰')),
                    "{:?}",
                    t.screen.shown()
                );
            }
        }
    }
});
