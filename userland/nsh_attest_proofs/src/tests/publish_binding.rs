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

//! The binding of a publish quote: the qualifying data is of this head,
//! this developer key and the publish context alone, so a quote made for a
//! machine document is refused, and the publish parser reads no machine
//! document: too long for it, and cut to its length, the magic is wrong.

use nsh_attest::publish::{check_publish, Publish, MAX_PUB};
use nsh_attest::{FormatFault, Refusal};

use crate::build::publish::Pub;
use crate::build::Spec;

#[test]
fn a_quote_under_the_machine_context_is_binding() {
    let mut p = Pub::honest([6; 32], [0xA7; 32]);
    let mut machine = blake3::Hasher::new();
    machine.update(b"nonos.attest.bind.v4");
    machine.update(&[6; 32]);
    machine.update(&[0xA7; 32]);
    p.quote.extra = machine.finalize().as_bytes().to_vec();
    let b = p.bytes();
    assert_eq!(check_publish(&Publish::parse(&b).unwrap()).err(), Some(Refusal::Binding));
}

#[test]
fn a_machine_document_is_not_a_publish_document() {
    let b = Spec::default().build();
    assert_eq!(Publish::parse(&b.doc).err(), Some(Refusal::Format(FormatFault::Oversize)));
    let head = &b.doc[..MAX_PUB];
    assert_eq!(Publish::parse(head).err(), Some(Refusal::Format(FormatFault::Magic)));
}
