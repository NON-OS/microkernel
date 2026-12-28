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

//! The line the lock step says when it asks for the passphrase again: once,
//! when the first copy is taken and the second field shown, and never for a
//! refused copy, a mismatch, a step back or the chosen passphrase.

use setup_screen_proofs::lock::{stage_line, LockStep, Stage, AGAIN_LINE};

const ENTER: u32 = 0x0D;
const ESC: u32 = 0x1B;

/* Each key of `keys`, and the line it would have said. */
fn said(step: &mut LockStep, keys: &[u32]) -> Vec<Option<&'static [u8]>> {
    keys.iter()
        .map(|&k| {
            let before = step.stage;
            let _ = step.key(k);
            stage_line(before, step.stage)
        })
        .collect()
}

fn typed(word: &str) -> Vec<u32> {
    word.chars().map(|c| c as u32).collect()
}

#[test]
fn the_line_names_the_second_copy_and_nothing_typed() {
    assert_eq!(AGAIN_LINE, b"[SETUP] lock: type the passphrase again\n");
}

#[test]
fn only_the_first_copy_taken_says_it() {
    let mut step = LockStep::new();
    let mut keys = typed("libctest1");
    keys.push(ENTER);
    let lines = said(&mut step, &keys);
    assert_eq!(step.stage, Stage::Again);
    assert_eq!(lines.iter().filter(|l| l.is_some()).count(), 1);
    assert_eq!(lines.last(), Some(&Some(AGAIN_LINE)));
    let mut keys = typed("libctest1");
    keys.push(ENTER);
    assert!(
        said(&mut step, &keys).iter().all(Option::is_none),
        "the chosen passphrase says nothing"
    );
    assert_eq!(step.stage, Stage::Chosen);
}

#[test]
fn a_refused_copy_a_mismatch_and_a_step_back_say_nothing() {
    let mut step = LockStep::new();
    let mut keys = typed("short");
    keys.push(ENTER);
    assert!(said(&mut step, &keys).iter().all(Option::is_none), "too short: still the first copy");
    assert_eq!(step.stage, Stage::New);
    let mut step = LockStep::new();
    let mut keys = typed("libctest1");
    keys.push(ENTER);
    let _ = said(&mut step, &keys);
    let mut keys = typed("otherword");
    keys.push(ENTER);
    assert!(said(&mut step, &keys).iter().all(Option::is_none), "a mismatch starts over, silently");
    assert_eq!(step.stage, Stage::New);
    let mut keys = typed("libctest1");
    keys.extend([ENTER, ESC]);
    let lines = said(&mut step, &keys);
    assert_eq!(lines[lines.len() - 2], Some(AGAIN_LINE), "asked again after the mismatch");
    assert_eq!(lines.last(), Some(&None), "Esc back to the first copy says nothing");
    assert_eq!(stage_line(Stage::Again, Stage::Chosen), None);
    assert_eq!(stage_line(Stage::Chosen, Stage::Again), None);
}

#[test]
fn the_screen_says_the_line_of_each_key() {
    let screen = include_str!("../../../capsule_setup_wizard/src/render/screens/lock.rs");
    let at = screen.find("pub fn on_key(").expect("on_key");
    let body = &screen[at..at + screen[at..].find("\n}\n").expect("its end")];
    assert!(
        body.contains("let before = ctx.lock.stage;\n    let keyed = ctx.lock.key(code);"),
        "{body}"
    );
    assert!(body.contains("crate::lock::stage_line(before, ctx.lock.stage)"), "{body}");
    assert!(body.contains("crate::server::say::say(line);"), "{body}");
}
