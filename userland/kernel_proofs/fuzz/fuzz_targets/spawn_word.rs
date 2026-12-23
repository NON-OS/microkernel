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

//! Any request word and lengths of `MkProcSpawn`, through the form word of
//! `src/syscall/microkernel/proc_spawn` (form.rs, start_form.rs), the stdio
//! routes (process/stdio_route) and the named word (named_word.rs), as they
//! ship and in the order `run` asks them (call.rs), against an independent
//! reading of request.rs: every word names exactly one form or is refused
//! (EINVAL) before any byte of the request is read, a bit no form claims
//! is refused, and NO_GRANT is a word of the tool form alone.

#![no_main]

use libfuzzer_sys::fuzz_target;

#[path = "../../../../src/security"]
mod security {
    pub mod local_build {
        pub mod named_word;
        pub mod start_rule;
    }
}

#[path = "../../../../src/process"]
mod process {
    pub mod stdio_route;
}

#[path = "../../../../src/syscall/microkernel/proc_spawn"]
mod spawn {
    mod form;
    mod start_form;

    use crate::process::stdio_route::Routes;
    use crate::security::local_build::named_word::{well_formed, Word};
    use crate::security::local_build::start_rule::Form;

    /// What `run` answers a word with, before it reads anything else.
    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    pub enum Answer {
        /// The named arm, and whether its word is well formed there.
        Named(bool),
        Inval,
        Form(Form),
    }

    /// The tests of `run` (call.rs), in its order, over the shipped files.
    pub fn shipped(w: Word) -> Answer {
        let release = w.reserved & form::RELEASE_FORM != 0;
        let routes = match form::routes_word(w.reserved) {
            Ok(routes) => routes,
            Err(_) => return Answer::Named(well_formed(w)),
        };
        if Routes::from_request(routes).is_none() {
            return Answer::Inval;
        }
        if release && w.cert_len != 0 {
            return Answer::Inval;
        }
        let tool = form::tool_form(
            w.reserved,
            release,
            w.cert_len,
            w.manifest_len,
            w.trailer_len,
            w.elf_len,
        );
        let Some(tool) = tool else { return Answer::Inval };
        Answer::Form(start_form::start_form(
            tool,
            release,
            w.cert_len,
            w.manifest_len,
            w.trailer_len,
        ))
    }
}

use security::local_build::named_word::Word;
use security::local_build::start_rule::Form;
use spawn::Answer;

/// request.rs and form.rs read on their own: the bits of the word, then
/// the lengths.
fn model(w: Word) -> Answer {
    let bit = |n: u32| w.reserved & (1 << n) != 0;
    let stdin = (w.reserved >> 4) & 3;
    let root = w.manifest_len != 0 && w.manifest_len <= 4096;
    if bit(10) {
        let only = w.reserved & !(1 << 10 | 0x3f) == 0;
        let ok = only && stdin <= 1 && w.cert_len == 0 && w.trailer_len == 0;
        return Answer::Named(ok && root && (1..=32).contains(&w.elf_len));
    }
    let (release, tool) = (bit(8), bit(9));
    let claimed = 0x3f | 1 << 8 | 1 << 9 | if tool { 1 << 11 } else { 0 };
    if w.reserved & !claimed != 0 || stdin > 1 {
        return Answer::Inval;
    }
    if release && w.cert_len != 0 {
        return Answer::Inval;
    }
    if tool {
        let alone = !release && w.cert_len == 0 && w.trailer_len == 0;
        return match alone && root && w.elf_len != 0 {
            true => Answer::Form(Form::Tool),
            false => Answer::Inval,
        };
    }
    Answer::Form(match (w.cert_len, release, w.manifest_len == 0 && w.trailer_len == 0) {
        (0, true, _) => Form::Release,
        (0, false, true) => Form::Copy,
        (0, false, false) => Form::Local,
        _ => Form::Signed,
    })
}

/// A length near the bounds the forms read, or any.
fn len(b: &[u8]) -> u32 {
    let raw = u32::from_le_bytes([b[0], b[1], b[2], b[3]]);
    match raw % 8 {
        0 => 0,
        1 => 1 + raw % 40,
        2 => 4095 + raw % 3,
        _ => raw >> 3,
    }
}

fuzz_target!(|data: &[u8]| {
    if data.len() < 20 {
        return;
    }
    let word = u32::from_le_bytes([data[0], data[1], data[2], data[3]]);
    // Most words keep to the low twelve bits, where every form lives.
    let reserved = if word & 1 << 31 != 0 { word } else { word & 0xfff };
    let w = Word {
        reserved,
        cert_len: len(&data[4..8]),
        manifest_len: len(&data[8..12]),
        trailer_len: len(&data[12..16]),
        elf_len: len(&data[16..20]),
    };
    assert_eq!(spawn::shipped(w), model(w), "{w:?}");
});
