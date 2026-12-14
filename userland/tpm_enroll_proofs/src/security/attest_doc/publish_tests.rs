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

//! The publish quote of ADR 0003 on a software TPM: one developer key gives
//! one key, two give two and neither is the machine key; a clear of the
//! owner ends the key, and a sealed owner gives the same key through its
//! policy; the document the kernel writes is the one
//! nsh_attest reads and checks, signer name included; and no handle is
//! left behind after a quote.

use nsh_attest::publish::{check_publish, qualified_name, Publish};

use super::publish_document::PublishDoc;
use super::publish_produce::produce_publish;
use crate::loader_floor::floor_seq::raise_with;
use crate::security::tpm::ak::publish_key::{create_publish, flush};
use crate::security::tpm::live::floor_release::here;
use crate::security::tpm::live::steps::load_test_ak;
use crate::security::tpm::live::swtpm::Swtpm;
use crate::security::tpm::live::tools::{held, tool};
use crate::security::tpm::owner::{seal, state};

fn point(app_key: &[u8; 32]) -> [u8; 64] {
    let key = create_publish(app_key).expect("made");
    let p = key.point;
    flush(key).expect("flushed");
    p
}

fn checked(doc: &PublishDoc) -> bool {
    let bytes = doc.encode();
    let p = Publish::parse(&bytes).expect("the reader reads what the kernel wrote");
    check_publish(&p).is_ok()
}

#[test]
fn one_developer_key_gives_one_key_and_two_give_two() {
    let Some(_t) = Swtpm::start("publish_key_same_and_apart") else { return };
    let (a, b) = (point(&[0xA1; 32]), point(&[0xB2; 32]));
    assert_eq!(point(&[0xA1; 32]), a, "the same key again, nothing stored");
    assert_ne!(a, b);
    let (_, machine) = load_test_ak();
    let holds = |p: &[u8; 64]| machine.area.windows(32).any(|w| w == &p[..32]);
    assert!(!holds(&a) && !holds(&b), "neither is the machine key");
}

#[test]
fn a_clear_of_the_owner_ends_the_key() {
    let Some(t) = Swtpm::start("publish_key_cleared") else { return };
    let before = point(&[0xA1; 32]);
    tool(Some(&t), "tpm2_clear", &["-c", "p"]);
    assert_ne!(point(&[0xA1; 32]), before);
}

#[test]
fn the_document_the_kernel_writes_passes_the_reader() {
    let Some(_t) = Swtpm::start("publish_quote_checks") else { return };
    let doc = produce_publish(&[0x66; 32], &[0xA7; 32]).expect("quoted");
    assert!(checked(&doc), "parse, quote over PCR 8 and 9, signature and signer name");
    let p = point(&[0xA7; 32]);
    assert_eq!(doc.ak_public, p);
    let name = qualified_name(&p);
    let bytes = doc.encode();
    let attest = Publish::parse(&bytes).expect("parsed").attest;
    assert!(attest.windows(34).any(|w| w == name), "the TPM wrote the name the reader computes");
    let mut other = PublishDoc { head: [0x67; 32], ..doc };
    assert!(!checked(&other), "another head is refused");
    other.head = [0x66; 32];
    other.app_key = [0xA8; 32];
    assert!(!checked(&other), "another developer key is refused");
}

#[test]
fn no_handle_is_left_after_sixteen_quotes() {
    let Some(t) = Swtpm::start("publish_flushed") else { return };
    let (before, _) = held(&t);
    for i in 0..16u8 {
        produce_publish(&[i; 32], &[0xA7; 32]).expect("quoted");
    }
    assert_eq!(held(&t).0, before, "after sixteen quotes");
}

#[test]
fn a_sealed_owner_gives_the_same_key_through_its_policy() {
    let Some(t) = Swtpm::start("publish_owner_sealed") else { return };
    let submit = |cmd: &[u8], out: &mut [u8]| {
        // SAFETY: the swtpm of the test, over TCP.
        unsafe { crate::security::tpm::transact(cmd, out) }.ok()
    };
    assert!(raise_with(submit, &here(&t), 1), "the pair of the loader in place");
    let before = point(&[0xA1; 32]);
    seal(true).expect("sealed");
    assert!(state().expect("state").owner_auth_set);
    assert_eq!(point(&[0xA1; 32]), before, "the policy session reaches the same key");
    assert!(checked(&produce_publish(&[0x66; 32], &[0xA1; 32]).expect("quoted")));
}
