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
//! The install gate: an honest receipt for the ELF being installed is
//! admitted with its id, kind and axiom count; any failed step, or another
//! the receipt of program, is refused.

mod common;

use nonos_receipt::{Chain, Link};
use nonos_receipt_check::{admit, Admitted, Refused, Why};

#[test]
fn an_honest_receipt_for_this_elf_is_admitted() {
    let b = common::bundle(4);
    let elf = common::blake3(common::attachments().elf.as_ref().unwrap());
    let id = Chain::decode(&b).unwrap().id();
    let trailer_digest = nonos_hash::sha256(common::attachments().trailer.as_ref().unwrap());
    let want =
        Admitted { receipt_id: id, kind: 4, extra_axioms: 0, trailer_digest, publisher: None };
    assert_eq!(admit(&b, &elf), Ok(want), "a machine document binds no developer key");
}

#[test]
fn another_programs_receipt_or_a_failed_step_is_refused() {
    let b = common::bundle(4);
    assert_eq!(admit(&b, &[0; 32]), Err(Refused::OtherElf));
    let elf = common::blake3(common::attachments().elf.as_ref().unwrap());
    let mut changed = b.clone();
    let at =
        nonos_receipt::split(&b).unwrap().links[1].body.as_ptr() as usize - b.as_ptr() as usize;
    changed[at] ^= 1;
    let refused = Refused::Step { link: Link::Source, field: "tree_hash", why: Why::Differs };
    assert_eq!(admit(&changed, &elf), Err(refused));
    let cut = &b[..100];
    assert!(matches!(admit(cut, &elf), Err(Refused::Step { link: Link::Tests, .. })));
}
