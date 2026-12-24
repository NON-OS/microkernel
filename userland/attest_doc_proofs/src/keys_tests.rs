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

//! Whose keys signed the kernel, and what the window may call a release.

use crate::boots::*;
use crate::proofs::judge::facts::*;
use crate::proofs::judge::guide::{code_words, guide, program_elsewhere, title};
use crate::proofs::judge::signed::Signed;
use crate::proofs::judge::state::State::{self, *};
use crate::proofs::judge::step::{Item, Step};
use crate::proofs::judge::verdict::Tone;
use crate::proofs::judge::Board;

const DEV: &str = "Development key";

fn under(keys: Keys) -> Facts {
    Facts { rollback: Some(held(keys)), ..good() }
}

fn says(b: &Board, item: Item) -> (State, &'static str) {
    b.step(item).map(|s| (s.state, s.word)).unwrap()
}

/// Everything the board shows of one boot, in one text.
fn text(b: &Board) -> String {
    let v = &b.verdict;
    let line = |s: &Step| format!("{} {} {}", s.word, s.result, s.reason);
    let mut all = vec![v.title.to_string(), v.proven.clone(), v.open.clone()];
    all.extend(b.steps().map(line));
    all.extend(b.programs.iter().map(|r| format!("{} {}", r.word, r.reason)));
    all.join("\n")
}

#[test]
fn the_keys_of_a_release_are_called_one() {
    let b = judged(&under(Keys::Release), &signed());
    let title = "This machine runs a proven kernel and only release programs.";
    assert_eq!((b.verdict.tone, b.verdict.title), (Tone::Proven, title));
    assert_eq!(says(&b, Item::Signature), (Proven, "Proven"));
    assert_eq!(says(&b, Item::Programs), (Proven, "In the release"));
}

#[test]
fn development_keys_are_named_in_the_title_the_signature_and_the_programs() {
    // The proof itself holds, as on an image built with keys of its own.
    let f = under(Keys::Development);
    for s in [signed(), Signed::Refused] {
        let b = judged(&f, &s);
        let title = "This machine runs on development keys, not a release.";
        assert_eq!((b.verdict.tone, b.verdict.title), (Tone::Open, title));
        for item in [Item::Signature, Item::Kernel, Item::Programs] {
            assert_eq!(says(&b, item), (NotCovered, DEV), "{item:?}");
        }
        assert_eq!(says(&b, Item::Proof), (Proven, "Proven"));
        assert!(b.verdict.proven.contains("the STARK proof"), "{}", b.verdict.proven);
        let why = "A development key signed this kernel.";
        assert!(b.verdict.open.ends_with(why), "{}", b.verdict.open);
        assert!(!text(&b).contains("In the release"));
    }
}

#[test]
fn keys_nobody_named_are_never_called_a_release() {
    for rollback in [Some(held(Keys::Unsaid)), Some(Rollback::Unsaid), None] {
        let community = programs(&[&CLEAN[..], &[P(9, "x", 0x19, Some(255))]].concat());
        for list in [programs(&CLEAN), community] {
            for s in [signed(), Signed::Refused] {
                let f = Facts { rollback, programs: Some(list.clone()), ..good() };
                let said = text(&judged(&f, &s));
                assert!(!said.contains("release"), "{said}");
            }
        }
        let b = judged(&Facts { rollback, ..good() }, &signed());
        let title = "This machine runs a proven kernel and only programs it checked.";
        assert_eq!((b.verdict.tone, b.verdict.title), (Tone::Proven, title));
        assert_eq!(says(&b, Item::Programs), (Proven, "In the signed tree"));
    }
}

#[test]
fn a_loader_nobody_measured_cannot_name_the_keys_of_a_release() {
    let own = Loader::SelfReported { measurement: LOADER, tree: tree([1; 32]) };
    for loader in [Some(own), Some(Loader::NoEvidence), Some(Loader::Refused(1)), None] {
        let f = |keys| Facts { loader, ..under(keys) }.keys();
        assert_eq!(f(Keys::Release), Keys::Unsaid);
        assert_eq!(f(Keys::Development), Keys::Development);
    }
}

/// What the pages of the board, of a program and of the code say to do.
fn pages(b: &Board) -> String {
    let page = |s: &Step| {
        let g = guide(s.item, b.keys);
        let said = [title(s.item), g.checked, g.against, g.limits, g.elsewhere];
        [&said[..], &[g.command.unwrap_or("")]].concat().join("\n")
    };
    let mut all: Vec<String> = b.steps().map(page).collect();
    all.extend([program_elsewhere(b.keys).into(), code_words(b.keys).into()]);
    all.join("\n")
}

#[test]
fn a_page_points_at_a_published_release_only_under_the_keys_of_one() {
    let read = |keys| judged(&under(keys), &signed());
    let released = pages(&read(Keys::Release));
    for said in ["published with the release", "trailer from the release:", "the release publishes"]
    {
        assert!(released.contains(said), "{said}");
    }
    for keys in [Keys::Unsaid, Keys::Development] {
        let said = pages(&read(keys)).to_lowercase();
        assert!(!said.contains("release") && !said.contains("publish"), "{said}");
        assert!(said.contains("from the build of this image:"));
    }
}

#[test]
fn the_signature_page_names_a_development_key_as_the_line_does() {
    let against = |keys| guide(Item::Signature, judged(&under(keys), &signed()).keys).against;
    assert!(against(Keys::Development).ends_with("It is a development key."));
    for keys in [Keys::Unsaid, Keys::Release] {
        assert!(!against(keys).contains("development"));
    }
}
