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

//! The build shape and link 7 (ADR 0003): a receipt of a build decodes to
//! the values it was written from, a publish document put in link 7 keeps
//! the head L6 and every byte before link 7, and emptied gives back the
//! receipt of the build byte for byte.

use nonos_receipt::*;

fn values() -> BuildValues {
    BuildValues {
        elf_digest: [1; 32],
        tree_hash: [2; 32],
        recipe_digest: [3; 32],
        trailer_digest: [4; 32],
    }
}

fn built() -> Vec<u8> {
    build_shape(&values()).encode().unwrap()
}

#[test]
fn the_build_shape_carries_its_four_values_and_an_empty_quote() {
    let r = Receipt::decode(&built()).unwrap();
    assert_eq!(r.build.elf_digest, [1; 32]);
    assert_eq!(r.results.elf_digest, [1; 32]);
    assert_eq!((r.build.tree_hash, r.source.tree_hash), ([2; 32], [2; 32]));
    assert_eq!(r.build.recipe_digest, [3; 32]);
    assert_eq!(r.admission.event_body[32..64], [4; 32]);
    assert_eq!(r.admission.event_body[64], KIND_LOCAL);
    assert_eq!(r.build.target, BUILD_TARGET);
    assert!(r.quote.document.is_empty());
}

#[test]
fn a_quote_keeps_the_head_and_every_byte_before_link_seven() {
    let b = built();
    let doc = vec![0x5a; MAX_PUBLISH_DOC];
    let q = quoted(&b, &doc).unwrap();
    let (before, after) = (Chain::decode(&b).unwrap(), Chain::decode(&q).unwrap());
    assert_eq!(after.head(), before.head());
    assert_ne!(after.id(), before.id());
    let at = split(&b).unwrap().links[6].head.as_ptr() as usize - b.as_ptr() as usize;
    assert_eq!(q[..at], b[..at]);
    assert_eq!(Receipt::decode(&q).unwrap().quote.document, doc);
}

#[test]
fn emptied_gives_back_the_receipt_of_the_build() {
    let b = built();
    assert_eq!(emptied(&quoted(&b, b"document").unwrap()).unwrap(), b);
    assert_eq!(emptied(&b).unwrap(), b);
}

#[test]
fn a_document_over_the_cap_is_refused() {
    let doc = vec![0; MAX_PUBLISH_DOC + 1];
    assert_eq!(quoted(&built(), &doc), Err(Error::BodyTooLong(Link::Quote)));
}

#[test]
fn a_receipt_with_bytes_after_link_seven_is_refused() {
    let mut b = built();
    b.push(0);
    assert!(quoted(&b, b"document").is_err());
}
