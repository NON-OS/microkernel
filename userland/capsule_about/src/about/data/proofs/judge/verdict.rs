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

//! The sentence at the top. It is built from the states under it, so it can
//! never say more than they do, and it always names what is not proven.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use super::chain::{DEVELOPMENT, LOADER_SAYS};
use super::facts::Keys;
use super::programs::OUTSIDE;
use super::share::Share;
use super::state::State;
use super::step::{Item, Step};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    /// Every step this window can settle is proven.
    Proven,
    /// Something was checked and did not hold.
    Failed,
    /// Nothing failed, and something is missing.
    Open,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Verdict {
    pub tone: Tone,
    pub title: &'static str,
    /// What was checked and held, when anything was.
    pub proven: String,
    /// What was not, and why the first of it was not.
    pub open: String,
    /// How much of the mark is filled.
    pub share: Share,
}

/// The name a step has inside a sentence.
pub fn spoken(step: &Step) -> &'static str {
    match step.item {
        Item::Loader => "the loader",
        Item::Signature => "the kernel signature",
        Item::Rollback => "the rollback check",
        Item::Proof => "the STARK proof",
        Item::Kernel => "the kernel",
        Item::Programs if step.proven() => "every program",
        Item::Programs if step.state == State::Failed => "a program nobody admitted",
        Item::Programs => "the full set of programs",
        Item::Document => "the TPM document",
        Item::Route => "the network route",
        Item::Memory => "device memory",
        Item::Kept => "what is kept",
        Item::Authority => "who holds authority",
    }
}

fn list(names: &[&str]) -> String {
    match names {
        [] => String::new(),
        [one] => String::from(*one),
        [head @ .., last] => format!("{} and {last}", head.join(", ")),
    }
}

/// What no check on this machine can show.
const NEWEST: &str = "Whether this is the newest release is not shown.";
/// The same when the loader did not name the keys.
const WHOSE: &str = "Whose keys signed this kernel is not shown.";

/// The step the title turns on: what failed, else a
/// development key, else what is missing, and the
/// rollback check last, which many machines have no floor for.
fn decisive<'a>(all: &[&'a Step]) -> Option<&'a Step> {
    let first = |keep: &dyn Fn(&Step) -> bool| all.iter().copied().find(|s| keep(s));
    first(&|s| s.state == State::Failed)
        .or_else(|| first(&|s| s.word == DEVELOPMENT))
        .or_else(|| first(&|s| !s.proven() && s.item != Item::Rollback))
        .or_else(|| first(&|s| !s.proven()))
}

fn first_sentence(text: &str) -> &str {
    text.find(". ").map_or(text, |end| &text[..=end])
}

/// `chain` is the boot chain and `document` what the TPM signed. The `facts`
/// about the machine have their own lines: they never lift the title. Open
/// device memory brings it down, and any other that failed is named here,
/// since its line may be below the window.
pub fn verdict(chain: &[Step], document: &Step, facts: &[Step], keys: Keys) -> Verdict {
    let open_memory = |s: &&Step| s.item == Item::Memory && s.state == State::Failed;
    let all: Vec<&Step> = chain
        .iter()
        .chain(core::iter::once(document))
        .chain(facts.iter().filter(open_memory))
        .collect();
    let named = |keep: &dyn Fn(&&&Step) -> bool| -> Vec<&'static str> {
        all.iter().filter(|s| keep(s)).map(|s| spoken(s)).collect()
    };
    let proven = named(&|s| s.proven());
    let failed = named(&|s| s.state == State::Failed);
    let open = named(&|s| !s.proven() && s.state != State::Failed);
    let (tone, title) = match failed.is_empty() {
        true => title(chain, document, keys),
        false if facts.iter().any(|s| open_memory(&s)) && failed.len() == 1 => {
            (Tone::Failed, "Device memory is open on this machine.")
        }
        false => (Tone::Failed, "A check failed on this boot."),
    };
    let proven = match proven.is_empty() {
        true => String::from("Nothing here is proven."),
        false => format!("Checked: {}.", list(&proven)),
    };
    let newest = if keys == Keys::Release { NEWEST } else { WHOSE };
    let because = decisive(&all).map_or(newest, |s| first_sentence(&s.reason));
    let open = match (tone, failed.is_empty()) {
        // At most the rollback is left, and its own sentence says what that is.
        (Tone::Proven, _) => String::from(because),
        (_, true) => format!("Not shown: {}. {because}", list(&open)),
        (_, false) => format!("Failed: {}. {because}", list(&failed)),
    };
    let wrong = facts.iter().filter(|s| s.state == State::Failed && !open_memory(s));
    let wrong: Vec<_> = wrong.map(spoken).collect();
    let open = match wrong.is_empty() {
        true => open,
        false => format!("{open} Needs a look: {}.", list(&wrong)),
    };
    Verdict { tone, title, proven, open, share: Share::of(&all) }
}

/// The title of a boot where nothing failed.
fn title(chain: &[Step], document: &Step, keys: Keys) -> (Tone, &'static str) {
    let of = |item| chain.iter().find(|s| s.item == item);
    let holds = |item| of(item).is_some_and(Step::proven);
    // The title is about which kernel runs, not how old it is, so a machine
    // without a rollback floor names that and keeps the title.
    let whole = chain.iter().all(|s| s.proven() || s.item == Item::Rollback) && !chain.is_empty();
    let release = keys == Keys::Release;
    if whole && document.proven() {
        let title = match release {
            true => "This machine runs a proven kernel and only release programs.",
            false => "This machine runs a proven kernel and only programs it checked.",
        };
        return (Tone::Proven, title);
    }
    let title = if of(Item::Signature).is_some_and(|s| s.word == DEVELOPMENT) {
        "This machine runs on development keys, not a release."
    } else if whole && release {
        "The kernel is proven and every program is in the release."
    } else if whole {
        "The kernel is proven and every program was checked."
    } else if holds(Item::Kernel) && of(Item::Programs).is_some_and(|s| s.word == OUTSIDE) {
        match release {
            true => "The kernel is proven. Not every program is in the release.",
            false => "The kernel is proven. Not every program is in the signed tree.",
        }
    } else if holds(Item::Kernel) {
        "The kernel is proven. The programs could not all be checked."
    } else if of(Item::Kernel).is_some_and(|s| s.word == LOADER_SAYS)
        && of(Item::Loader).is_some_and(|s| s.state != State::Unread)
    {
        "The loader says this is proven. Nothing measured the loader."
    } else {
        "This boot is not proven."
    };
    (Tone::Open, title)
}
