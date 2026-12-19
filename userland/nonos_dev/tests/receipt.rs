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

//! The receipt `nonos dev build` writes: it decodes, it names the program,
//! its sources and its trailer, every step a build can fill passes the
//! checker, and the checker refuses it at the quote, by name.

use nonos_dev::{built_receipt, receipt, Made, KIND_LOCAL, TREE_DOMAIN};
use nonos_receipt::{Bundle, File, Link, Receipt};
use nonos_receipt_check::{admit, check, tree_hash, Mode, Refused, Status};

const SOURCES: [(&str, &[u8]); 2] =
    [("src/main.rs", b"fn main() {}\n"), ("app.manifest", b"name hello\n")];

fn made() -> Made<'static> {
    let tree = nonos_dev::over(TREE_DOMAIN, &SOURCES).expect("a tree hash");
    Made { program: b"\x7fELF program", tree, recipe: [7; 32], trailer: b"trailer" }
}

#[test]
fn the_tree_hash_is_the_checker_one() {
    let files: Vec<File> =
        SOURCES.iter().map(|(p, b)| File { path: (*p).into(), bytes: b.to_vec() }).collect();
    assert_eq!(nonos_dev::over(TREE_DOMAIN, &SOURCES), tree_hash(&files));
    let r = Receipt::decode(&receipt(&made()).expect("a receipt")).expect("it decodes");
    assert_eq!(Some(r.source.tree_hash), tree_hash(&files));
}

#[test]
fn it_names_the_program_trailer_and_recipe() {
    let r = Receipt::decode(&receipt(&made()).expect("a receipt")).expect("it decodes");
    assert_eq!(r.build.elf_digest, *blake3::hash(made().program).as_bytes());
    assert_eq!(r.results.elf_digest, r.build.elf_digest);
    assert_eq!(r.build.recipe_digest, [7; 32]);
    assert_eq!(r.admission.trailer_digest(), nonos_hash::sha256(b"trailer"));
    assert_eq!(r.admission.kind(), KIND_LOCAL);
    assert_eq!((r.tests.seal_count, r.results.outcomes.len()), (0, 0));
    assert!(r.quote.document.is_empty());
}

#[test]
fn every_step_but_the_quote_passes() {
    let bytes = receipt(&made()).expect("a receipt");
    let report = check(&bytes, Mode::Receipt);
    for s in &report.steps {
        match s.link {
            Link::Quote => assert!(matches!(s.status, Status::Fail { field: "document", .. })),
            _ => assert_eq!(s.status, Status::Pass, "{:?}", s.link),
        }
    }
    let (_, chain) = Bundle::decode(&bytes).expect("a bundle");
    assert_eq!(report.receipt_id, Some(chain.id()));
}

#[test]
fn admit_names_the_quote() {
    let bytes = receipt(&made()).expect("a receipt");
    let elf = *blake3::hash(made().program).as_bytes();
    match admit(&bytes, &elf) {
        Err(Refused::Step { link: Link::Quote, field: "document", .. }) => {}
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_path_longer_than_a_u16_has_no_tree_hash() {
    let long = "a".repeat(usize::from(u16::MAX) + 1);
    assert!(nonos_dev::over(TREE_DOMAIN, &[(long.as_str(), b"x".as_slice())]).is_none());
}

/// BLAKE3 of the receipt of `made()` as `nonos dev build` wrote it before
/// the writer moved to nonos_receipt (ADR 0003, unit 1): the move changes
/// no byte.
const WRITTEN: &str = "a06cc735f7d79cd8b93557f1eb30e8a4b81bcf17dd10d20c15c5e9703b5a4215";

#[test]
fn the_receipt_is_the_bytes_it_was() {
    let bytes = receipt(&made()).expect("a receipt");
    assert_eq!(blake3::hash(&bytes).to_hex().as_str(), WRITTEN);
}

#[test]
fn a_published_receipt_gives_back_the_receipt_of_its_build() {
    let built = receipt(&made()).expect("a receipt");
    assert_eq!(built_receipt(&built).as_deref(), Some(built.as_slice()));
    let published = nonos_receipt::quoted(&built, b"a publish document").expect("quoted");
    assert_ne!(published, built);
    assert_eq!(built_receipt(&published), Some(built));
    assert_eq!(built_receipt(b"not a receipt"), None);
}
