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

//! The three questions a person asks first, each answered in one state from
//! the lines of the board under it: is this the NØNOS that was released, is
//! every running program admitted and holding only what it was admitted
//! with, and can anything outside read or change the disk and the memory.
//! An answer is `Proven` only when every line it rests on is; one line that
//! failed makes it `Failed`; a development key never answers yes; anything
//! else says which line is not settled. It reads the board and adds no
//! check of its own.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use super::board::Board;
use super::facts::Keys;
use super::state::State;
use super::step::{Item, Step};
use super::verdict::spoken;

pub const RELEASED: &str = "Is this the NØNOS that was released?";
pub const ADMITTED: &str = "Is every running program admitted, with only its admitted rights?";
pub const OUTSIDE: &str = "Can anything outside read or change my disk or memory?";

/// The lines each question rests on, in board order.
pub const RELEASED_LINES: [Item; 6] =
    [Item::Loader, Item::Signature, Item::Rollback, Item::Proof, Item::Kernel, Item::Document];
pub const ADMITTED_LINES: [Item; 2] = [Item::Programs, Item::Authority];
pub const OUTSIDE_LINES: [Item; 2] = [Item::Memory, Item::Kept];

const DEVELOPMENT: &str = "This is a development image: a development key signed the kernel, \
                           so it is not a release, whatever else holds.";
const NEWEST: &str = " Whether it is the newest release is not shown.";
const ITSELF: &str = " This machine judges itself here; another machine that has enrolled it \
                      settles it, see TPM document.";
/// Devices held to their memory under a current document of the TPM.
const CONFINED: &str = "Devices keep to the memory they were given, and the document of the TPM \
                        binds it.";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Answer {
    pub question: &'static str,
    pub state: State,
    /// The answer in a word or two.
    pub word: &'static str,
    /// Why, in a sentence: the line it turns on.
    pub said: String,
    /// The lines of the board it rests on.
    pub lines: &'static [Item],
}

fn rested<'a>(b: &'a Board, lines: &[Item]) -> Vec<&'a Step> {
    lines.iter().filter_map(|i| b.step(*i)).collect()
}

/// The one state of a set of lines, and the line it turns on: the first
/// that failed, else a missing one, else the first not settled; `None`
/// when all are proven or one is missing.
fn settle<'a>(steps: &[&'a Step], wanted: usize) -> (State, Option<&'a Step>) {
    if let Some(s) = steps.iter().find(|s| s.state == State::Failed) {
        return (State::Failed, Some(s));
    }
    // A line missing from the board is not a pass, and is said first.
    if steps.len() < wanted {
        return (State::Unread, None);
    }
    match steps.iter().find(|s| !s.proven()) {
        Some(s) => (s.state, Some(s)),
        None => (State::Proven, None),
    }
}

fn because(s: Option<&Step>) -> String {
    match s {
        Some(s) => format!("{}: {}", capital(spoken(s)), s.reason),
        None => String::from("A line it rests on is missing from this boot's board."),
    }
}

fn capital(name: &str) -> String {
    let mut c = name.chars();
    c.next().map_or_else(String::new, |f| f.to_uppercase().chain(c).collect())
}

pub fn released(b: &Board) -> Answer {
    let steps = rested(b, &RELEASED_LINES);
    let (state, on) = settle(&steps, RELEASED_LINES.len());
    let (state, word, said) = match (state, b.keys) {
        (State::Failed, _) => (State::Failed, "No", because(on)),
        (_, Keys::Development) => {
            (State::NotCovered, "Development image", String::from(DEVELOPMENT))
        }
        (State::Proven, Keys::Release) => {
            let said = format!(
                "The loader, the kernel signature, the rollback check, the STARK proof, the \
                 kernel and the TPM document all hold, under the release keys.{NEWEST}{ITSELF}"
            );
            (State::Proven, "Yes", said)
        }
        (State::Proven, _) => (
            State::NotChecked,
            "Not shown",
            String::from("Whose keys signed this kernel is not shown."),
        ),
        (s, _) => (s, "Not shown", because(on)),
    };
    Answer { question: RELEASED, state, word, said, lines: &RELEASED_LINES }
}

pub fn admitted(b: &Board) -> Answer {
    let steps = rested(b, &ADMITTED_LINES);
    let (state, on) = settle(&steps, ADMITTED_LINES.len());
    let (word, said) = match state {
        State::Failed => ("No", because(on)),
        State::Proven => (
            "Yes",
            String::from(
                "Every running program is admitted, and the process table holds every rule on \
                 what each may do.",
            ),
        ),
        _ => ("Not shown", because(on)),
    };
    Answer { question: ADMITTED, state, word, said, lines: &ADMITTED_LINES }
}

pub fn outside(b: &Board) -> Answer {
    let steps = rested(b, &OUTSIDE_LINES);
    let (state, on) = settle(&steps, OUTSIDE_LINES.len());
    // "No" is the good answer here; the disk is only ever stated by the
    // kernel, so this answer is never proven by what this window reads. The
    // lines settle in order, so the disk is the line it turns on only once
    // memory is proven; then it says both.
    let (word, said) = match (state, on) {
        (State::Failed, _) => ("Yes, memory is open", because(on)),
        (State::Proven, _) => ("No", format!("{CONFINED} What is kept on the disk is encrypted.")),
        (_, Some(kept)) if kept.item == Item::Kept && kept.state == State::Stated => (
            "In part",
            format!("{CONFINED} What is kept is the word of the kernel alone: {}", kept.reason),
        ),
        _ => ("Not proven", because(on)),
    };
    Answer { question: OUTSIDE, state, word, said, lines: &OUTSIDE_LINES }
}

pub fn answers(b: &Board) -> [Answer; 3] {
    [released(b), admitted(b), outside(b)]
}
