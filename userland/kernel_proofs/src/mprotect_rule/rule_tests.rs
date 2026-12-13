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

//! Every protection against every state of a page (protect_rule.rs).

use super::super::consts::{PROT_EXEC, PROT_READ, PROT_WRITE};
use super::super::page_bits::page_bits;
use super::super::protect_rule::{first_refusal, page_refusal, prot_refused, PageNow, Refusal};

const R: u32 = PROT_READ;
const RW: u32 = PROT_READ | PROT_WRITE;
const RX: u32 = PROT_READ | PROT_EXEC;

fn states() -> impl Iterator<Item = PageNow> {
    (0..8u8).map(|b| PageNow { exec: b & 1 != 0, held: b & 2 != 0, relro: b & 4 != 0 })
}

/// The page after it took `prot`: what the leaf then says.
fn after(now: PageNow, prot: u32) -> PageNow {
    PageNow { exec: page_bits(prot).exec, ..now }
}

#[test]
fn every_protection_against_every_page_state() {
    for prot in (0..8u32).filter(|p| !prot_refused(*p)) {
        let bits = page_bits(prot);
        for now in states() {
            let refused = now.held
                || (bits.exec && !now.exec)
                || (bits.write && now.exec)
                || (bits.write && now.relro);
            let want = refused.then_some(Refusal::Acces);
            assert_eq!(page_refusal(Some(now), prot), want, "{prot:#x} on {now:?}");
        }
        assert_eq!(page_refusal(None, prot), Some(Refusal::NoMem), "an unmapped page");
    }
}

#[test]
fn execute_is_never_gained_and_write_never_meets_execute() {
    for prot in 0..8u32 {
        for now in states().filter(|n| page_refusal(Some(*n), prot).is_none()) {
            let next = after(now, prot);
            assert!(!next.exec || now.exec, "{prot:#x} gave execute to {now:?}");
            assert!(!(page_bits(prot).write && now.exec), "{prot:#x} wrote {now:?}");
        }
    }
}

#[test]
fn code_made_read_only_never_runs_again_but_may_become_data() {
    let text = PageNow { exec: true, held: false, relro: false };
    assert_eq!(page_refusal(Some(text), RX), None, "RX to RX");
    assert_eq!(page_refusal(Some(text), RW), Some(Refusal::Acces), "write on code");
    let read = after(text, R);
    assert_eq!(page_refusal(Some(text), R), None, "RX to R");
    assert_eq!(page_refusal(Some(read), RX), Some(Refusal::Acces), "RX, R, RX");
    assert_eq!(page_refusal(Some(read), RW), None, "RX, R, RW: data now");
    let none = after(text, 0);
    assert_eq!(page_refusal(Some(text), 0), None, "RX to PROT_NONE");
    assert_eq!(page_refusal(Some(none), RX), Some(Refusal::Acces), "RX, NONE, RX");
}

#[test]
fn relro_never_takes_write_and_held_pages_take_nothing() {
    let relro = PageNow { exec: false, held: false, relro: true };
    assert_eq!(page_refusal(Some(relro), RW), Some(Refusal::Acces));
    assert_eq!(page_refusal(Some(relro), R), None, "read only stays allowed");
    assert_eq!(page_refusal(Some(relro), 0), None);
    let held = PageNow { exec: false, held: true, relro: false };
    for prot in [0, R, RW, RX] {
        assert_eq!(page_refusal(Some(held), prot), Some(Refusal::Acces), "{prot:#x}");
    }
}

#[test]
fn write_with_execute_and_unknown_bits_are_refused() {
    assert!(prot_refused(PROT_WRITE | PROT_EXEC));
    assert!(prot_refused(PROT_READ | PROT_WRITE | PROT_EXEC));
    for bit in (3..32).map(|b| 1u32 << b) {
        assert!(prot_refused(PROT_READ | bit), "{bit:#x}");
    }
    for prot in [0, R, PROT_WRITE, RW, PROT_EXEC, RX] {
        assert!(!prot_refused(prot), "{prot:#x}");
    }
}

#[test]
fn a_range_is_refused_whole_by_its_first_refusal_in_address_order() {
    let data = Some(PageNow { exec: false, held: false, relro: false });
    let held = Some(PageNow { exec: false, held: true, relro: false });
    assert_eq!(first_refusal([data, data, data], RW), None);
    assert_eq!(first_refusal([data, None, held], RW), Some(Refusal::NoMem));
    assert_eq!(first_refusal([data, held, None], RW), Some(Refusal::Acces));
    assert_eq!(first_refusal([data, data, None], R), Some(Refusal::NoMem), "a hole at the end");
}
