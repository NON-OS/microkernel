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

//! The words a reader of a receipt is shown for each note of a step.

use nonos_receipt_check::Note;

use crate::receipt::hex;

fn kind(k: u8) -> &'static str {
    match k {
        1 => "kind 1, vendor",
        2 => "kind 2, path only",
        3 => "kind 3, developer root",
        // Never "vendor": a local build is shown as what it is.
        4 => "kind 4, local build",
        _ => "an unknown kind",
    }
}

pub(crate) fn note(n: &Note) -> String {
    match n {
        Note::NoTests => "no tests".into(),
        Note::TestFilesNotGiven => "test files not given: the seal root is not recomputed".into(),
        Note::SourceNotGiven => "source not given: the tree hash is not recomputed".into(),
        Note::ElfNotGiven => "ELF not given: its digest is not recomputed".into(),
        Note::InferencesNotGiven(n) => format!("{n} inference records not given"),
        Note::ProofSourcesNotGiven => {
            "Lean sources not given: lean_tree_hash not recomputed".into()
        }
        Note::ProofsNotRechecked => {
            "proofs not re-checked: only their digests were compared".into()
        }
        Note::ExtraAxioms(n) => format!("{n} axioms beyond propext, Classical.choice, Quot.sound"),
        Note::AdmissionKind(k) => format!("admitted as {}", kind(*k)),
        Note::TrailerNotGiven => "trailer not given: its digest is not recomputed".into(),
        Note::RegistryNotCompared => {
            "registry entry not compared: the program may have ended".into()
        }
        Note::QuotedAtPublish { pcr8, pcr9 } => {
            format!("quoted at publish, key not certified: pcr8 {} pcr9 {}", hex(pcr8), hex(pcr9))
        }
    }
}
