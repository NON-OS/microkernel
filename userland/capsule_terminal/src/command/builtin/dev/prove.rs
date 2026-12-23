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

//! `nonos dev prove NAME`: what the files `nonos dev build` left under out/
//! prove of the app in folder NAME, and what they do not, checked here as
//! publish and an importing machine check them
//! (nonos_dev_release_check::proven). It changes nothing.

use nonos_dev::layout;
use nonos_dev_release_check::{proven, Out};
use nonos_terminal_start::valid;

use crate::command::output::Output;
use crate::term::state::State;

/// More than a receipt takes, a quoted one included.
const RECEIPT_MAX: u32 = 64 * 1024;

pub fn prove(state: &mut State, args: &[&[u8]]) -> bool {
    let name = match args {
        [name] if valid(name) => core::str::from_utf8(name).unwrap_or(""),
        _ => return super::grant::say(state, b"usage: nonos dev prove NAME"),
    };
    let file =
        |state: &mut State, rel: &str, max: u32| super::app::file(state, "prove", name, rel, max);
    let read = (
        file(state, "app.manifest", nonos_dev::MAX_MANIFEST as u32),
        file(state, &layout::program(name), super::app::PROGRAM_MAX),
        file(state, &layout::recipe(name), 66),
        file(state, &layout::trailer(name), 4096),
        file(state, &layout::root(name), 33),
        file(state, &layout::receipt(name), RECEIPT_MAX),
    );
    let (Ok(text), Ok(program), Ok(recipe), Ok(trailer), Ok(root), Ok(receipt)) = read else {
        let line =
            alloc::format!("nonos dev prove: {name} is not built; run nonos dev build {name}");
        return super::grant::say(state, line.as_bytes());
    };
    let out = Out {
        program: &program,
        recipe: &recipe,
        trailer: &trailer,
        root: &root,
        receipt: &receipt,
    };
    match proven(name, &text, &out) {
        Ok(lines) => {
            let mut o = Output::new(&mut state.scrollback);
            lines.iter().for_each(|l| o.writeln(l.as_bytes()));
            true
        }
        Err(line) => super::grant::say(state, line.as_bytes()),
    }
}
