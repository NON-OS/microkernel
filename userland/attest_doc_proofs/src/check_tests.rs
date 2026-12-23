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

//! The check of a document in the window, against documents laid out by the
//! encoder of the kernel and signed by a TPM the proofs hold.

use crate::proofs::check::{check, pcr9, Taken};
use crate::proofs::judge::signed::{Checked, Signed};
use crate::tpm::document::AttestationDoc;
use crate::tpm::{register_9, Machine, ENTRY_LEN};

const SENT: [u8; 32] = [0x5A; 32];

/// `n` registry entries, the firmware first.
fn entries(n: u32) -> Vec<u8> {
    (0..n)
        .flat_map(|pid| {
            let caps = 0x19u64 + u64::from(pid);
            [&pid.to_be_bytes()[..], &[pid as u8 + 1; 32], &caps.to_be_bytes(), &[0]].concat()
        })
        .collect()
}

fn machine() -> Machine {
    Machine::new(SENT, entries(4), [9; 32])
}

fn settle(m: &Machine, before: &[u8], after: &[u8]) -> Signed {
    let document = m.document();
    check(Taken {
        document: &document,
        challenge: &SENT,
        before,
        after,
        asked: "now".into(),
        at_ms: Some(7),
    })
}

fn alone(m: &Machine) -> Signed {
    settle(m, &m.entries, &m.entries)
}

type Edit = fn(&mut AttestationDoc);

fn edited(edit: Edit) -> Signed {
    alone(&Machine { edit, ..machine() })
}

fn good(s: Signed) -> Checked {
    match s {
        Signed::Checked(c) => *c,
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_document_the_tpm_signed_over_this_list_is_checked() {
    let c = good(alone(&machine()));
    assert_eq!((c.entries, c.log, c.pcr8, c.pcr9), (4, true, [8; 32], [9; 32]));
    assert_eq!((c.unit, c.dma_held), (Some("Intel VT-d"), true));
    assert_eq!(c.registry, nsh_attest::steps::fold(&entries(4)));
    assert_eq!((c.asked.as_str(), c.at_ms), ("now", Some(7)));
}

#[test]
fn a_change_after_the_signature_is_named() {
    let cases: [(Edit, &str); 8] = [
        (|d| d.challenge[0] ^= 1, "the challenge"),
        (|d| d.registry_root[0] ^= 1, "what the signature covers"),
        (|d| d.release_set[0] ^= 1, "what the signature covers"),
        (|d| d.iommu_enforcing = false, "what the signature covers"),
        (|d| d.identity_devices = 1, "what the signature covers"),
        (|d| d.pcrs[6][0] ^= 1, "the registers"),
        (|d| d.signature[20] ^= 1, "the signature"),
        (|d| d.capsule_count += 1, "the count of programs"),
    ];
    for (edit, name) in cases {
        assert_eq!(edited(edit), Signed::Failed(name));
    }
}

#[test]
fn another_key_and_an_old_answer_are_refused() {
    let other = edited(|d| d.ak_public[5] ^= 1);
    assert!(matches!(other, Signed::Failed(_)), "{other:?}");
    let old = Machine::new([1; 32], entries(4), [9; 32]);
    assert_eq!(alone(&old), Signed::Failed("the challenge"));
}

#[test]
fn a_registry_the_kernel_calls_incomplete_is_never_checked() {
    let s = edited(|d| d.registry_complete = false);
    assert_eq!(s, Signed::Failed("a complete list"));
}

#[test]
fn every_cut_and_every_byte_too_many_is_malformed() {
    let m = machine();
    let whole = m.document();
    let try_ = |document: &[u8]| {
        let (before, after) = (&m.entries[..], &m.entries[..]);
        check(Taken {
            document,
            challenge: &SENT,
            before,
            after,
            asked: String::new(),
            at_ms: None,
        })
    };
    for end in 0..whole.len() {
        assert_eq!(try_(&whole[..end]), Signed::Malformed, "cut at {end}");
    }
    assert_eq!(try_(&[&whole[..], &[0]].concat()), Signed::Malformed);
}

#[test]
fn a_list_that_moved_is_changed_and_a_list_that_was_never_signed_fails() {
    let m = machine();
    let more = entries(5);
    assert_eq!(settle(&m, &m.entries, &more), Signed::Changed);
    assert_eq!(settle(&m, &more, &m.entries), Signed::Changed);
    assert_eq!(settle(&m, &more, &entries(6)), Signed::Changed);
    assert_eq!(settle(&m, &more, &more), Signed::Failed("the list of programs"));
    let mut swapped = m.entries.clone();
    swapped.rotate_left(ENTRY_LEN);
    assert_eq!(settle(&m, &swapped, &swapped), Signed::Failed("the list of programs"));
}

#[test]
fn a_signature_over_another_set_of_programs_fails() {
    let other = Machine { set: Some([7; 32]), ..machine() };
    assert_eq!(alone(&other), Signed::Failed("the set of programs"));
}

#[test]
fn a_log_that_gives_other_values_fails_and_none_is_said() {
    let cut = edited(|d| d.log.truncate(d.log.len() - 1));
    assert_eq!(cut, Signed::Failed("the log of the firmware"));
    let false_log = edited(|d| *d.log.last_mut().unwrap() ^= 1);
    let named = Signed::Failed("the log of the firmware");
    // The last event is of a register the check does not replay, so a change
    // in its text passes; one in an event of register 0 does not.
    assert!(false_log == named || matches!(false_log, Signed::Checked(_)));
    assert_eq!(edited(|d| d.log[120] ^= 1), named);
    assert!(!good(alone(&Machine { log: false, ..machine() })).log);
}

#[test]
fn device_memory_is_held_only_with_a_known_unit_and_nothing_beside_it() {
    for vendor in 0..6u8 {
        for enforcing in [false, true] {
            for grants in [0u32, 1, u32::MAX] {
                for identity in [0u32, 1] {
                    let dma = (vendor, enforcing, grants, identity);
                    let Signed::Checked(c) = alone(&Machine { dma, ..machine() }) else { continue };
                    let known = (1..=4).contains(&vendor);
                    let want = known && enforcing && grants == 0 && identity == 0;
                    assert_eq!(c.dma_held, want, "{dma:?}");
                    assert_eq!((c.unconfined, c.open_devices), (grants, identity));
                }
            }
        }
    }
}

#[test]
fn register_9_is_the_value_the_loader_leaves() {
    let (kernel, root) = ([1; 32], [2; 32]);
    assert_eq!(pcr9(&kernel, &root), register_9(&kernel, &root));
    assert_ne!(pcr9(&kernel, &root), pcr9(&root, &kernel));
}
