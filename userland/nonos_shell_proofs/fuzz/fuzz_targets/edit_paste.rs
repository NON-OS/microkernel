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

//! Any bytes pasted: they go into the line as text (cut to its bound, line
//! ends read as one), never run without Enter, and draw without a byte the
//! terminal would act on.

use libfuzzer_sys::fuzz_target;
use nonos_shell::edit::buffer::MAX_BUF;
use nonos_shell_proofs::edit_kit::Term;

fuzz_target!(|data: &[u8]| {
    // The end mark cannot be pasted: a terminal never sends it inside one.
    if data.windows(6).any(|w| w == b"\x1b[201~") {
        return;
    }
    let mut t = Term::new(30, 10);
    t.read();
    let mut paste = b"\x1b[200~".to_vec();
    paste.extend_from_slice(data);
    paste.extend_from_slice(b"\x1b[201~");
    t.send(&paste);
    assert!(t.lines().is_empty(), "a paste never runs by itself");
    assert!(t.screen.stray.is_empty(), "{:?}", t.screen.stray);
    let line = t.ed.line();
    assert!(line.len() <= MAX_BUF);
    let text = String::from_utf8_lossy(data).replace("\r\n", "\n").replace('\r', "\n");
    assert!(text.as_bytes().starts_with(line), "the line is the paste, cut to the bound");
});
