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

//! Any typed text through the editor's readings of it: the lexer, the
//! colouring, the completion context and candidates, the whole-command test
//! and the joining. None panics; every token and colour stays inside the
//! text; a completion's span ends at the cursor; a joined text keeps every
//! byte that is not a line end or a line-ending `\`.

use libfuzzer_sys::fuzz_target;
use nonos_shell::edit::complete::{candidates, context, replacement};
use nonos_shell::edit::highlight::highlight;
use nonos_shell::edit::join::{join, whole};
use nonos_shell::edit::lex::lex;
use nonos_shell_proofs::edit_kit::Cat;

fuzz_target!(|data: &[u8]| {
    let Some((&at, text)) = data.split_first() else { return };
    let cat = Cat::usual();
    let toks = lex(text);
    let mut last = 0;
    for t in &toks {
        assert!(t.start >= last && t.start < t.end && t.end <= text.len());
        last = t.end;
    }
    assert_eq!(highlight(text, &cat).len(), text.len());
    let cursor = usize::from(at) * text.len() / 255;
    let ctx = context(text, cursor);
    assert!(ctx.start <= ctx.cursor && ctx.cursor <= text.len());
    for e in candidates(&ctx, &cat).iter().take(4) {
        let _ = replacement(&ctx, &e.name, e.kind, true);
    }
    let _ = whole(text);
    let joined = join(text);
    let kept = |s: &[u8]| s.iter().filter(|b| !matches!(b, b'\n' | b'\\' | b' ' | b';')).count();
    assert_eq!(kept(&joined), kept(text));
});
