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

//! The line for the document the TPM signs.

use alloc::format;
use alloc::string::ToString;

use super::facts::Facts;
use super::signed::{Checked, Signed};
use super::state::State::{Failed, NotChecked, NotCovered, Proven};
use super::step::{Item, Step};
use super::text::hex;

/// A document over another list, or an old one, was good when it was signed
/// and does not speak for this machine now.
pub fn step(f: &Facts, s: &Signed) -> Step {
    let step = answer(s);
    if step.proven() && !s.current(f.registry, f.now_ms) {
        let why = "It was good when the TPM signed it. The list of programs changed since then, \
                   or more than five minutes passed.";
        let step = step.worded("Out of date");
        return Step { state: NotCovered, reason: why.into(), ..step };
    }
    step
}

fn answer(s: &Signed) -> Step {
    let step = |state, result: &str, why: &str| Step::new(Item::Document, state, result, why);
    match s {
        Signed::NotAsked => step(NotChecked, "", "The TPM has not been asked yet."),
        Signed::NoChallenge => step(
            NotChecked,
            "",
            "The kernel gave no random number to ask the TPM with, so nothing was asked.",
        ),
        Signed::Paced => step(
            NotChecked,
            "",
            "The kernel signs one of these a second at most. Check again in a moment.",
        ),
        Signed::Refused => step(
            NotChecked,
            "",
            "The kernel gave no signed document. Either this machine has no usable TPM or the \
             kernel cannot vouch for everything that runs. By design it does not say which.",
        )
        .worded("No document"),
        Signed::Changed => step(
            NotChecked,
            "",
            "A program started or stopped while the TPM was signing. Check again.",
        ),
        Signed::Malformed => {
            step(Failed, "unknown form", "What came back is not a document this window can read.")
        }
        Signed::Failed(name) => {
            step(Failed, name, "The document came back and a check on it failed.")
                .value("Failed check", name.to_string())
        }
        Signed::Checked(c) => checked(c),
    }
}

fn checked(c: &Checked) -> Step {
    let why = if c.log {
        "The TPM signed this list of programs for a fresh challenge. This window checked the \
         signature, the list and the log of the firmware."
    } else {
        "The TPM signed this list of programs for a fresh challenge. This window checked the \
         signature and the list. The firmware gave no log to check."
    };
    Step::new(Item::Document, Proven, &format!("signed {}", c.asked), why)
        .value("Signed list root", hex(&c.registry))
        .value("Entries under it", c.entries.to_string())
        .value("TPM register 8, the loader", hex(&c.pcr8))
        .value("TPM register 9, the kernel", hex(&c.pcr9))
        .value("Key of the TPM", hex(&c.key))
}
