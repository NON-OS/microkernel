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

//! The root table the boot reads its tables from (parser/root_pick.rs),
//! each fallback driven with tables that read or not: the XSDT when it
//! reads; the RSDT, on a registry made fresh, when the XSDT does not or
//! is not named; no table with neither, the last refusal the answer and
//! each failure said once, in order. The boot takes the pick as it is.

use crate::arch::x86_64::acpi::parser::other::missing::{NO_ROOT, XSDT_NOT_READ};
use crate::arch::x86_64::acpi::parser::root_pick::{pick, Root};
use alloc::vec::Vec;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Refused {
    NoRoot,
    Xsdt,
    Rsdt,
}

/// What each step did to the registry, in order, and what was said.
#[derive(Default)]
struct Reg {
    did: Vec<&'static str>,
    said: Vec<(&'static str, Refused)>,
}

/// The pick on a machine whose RSDP names the XSDT and the RSDT as `names`
/// and whose tables read as `reads` (XSDT, RSDT).
fn run(names: (bool, bool), reads: (bool, bool)) -> (Result<Root, Refused>, Reg) {
    let mut reg = Reg::default();
    let mut said = Vec::new();
    let mut read = |r: &mut Reg, root| match root {
        Root::Xsdt => {
            r.did.push("xsdt");
            if reads.0 {
                Ok(())
            } else {
                Err(Refused::Xsdt)
            }
        }
        Root::Rsdt => {
            r.did.push("rsdt");
            if reads.1 {
                Ok(())
            } else {
                Err(Refused::Rsdt)
            }
        }
    };
    let mut fresh = |r: &mut Reg| r.did.push("fresh");
    let mut say = |line: &'static str, e: &Refused| said.push((line, *e));
    let names = [names.0, names.1];
    let got = pick(&mut reg, names, Refused::NoRoot, &mut read, &mut fresh, &mut say);
    reg.said = said;
    (got, reg)
}

#[test]
fn an_xsdt_that_reads_is_the_root_and_the_rsdt_is_never_read() {
    let (got, r) = run((true, true), (true, true));
    assert_eq!(got, Ok(Root::Xsdt));
    assert_eq!(r.did, ["xsdt"]);
    assert!(r.said.is_empty(), "nothing to say");
}

#[test]
fn an_xsdt_that_does_not_read_gives_way_to_the_rsdt_on_a_fresh_registry() {
    let (got, r) = run((true, true), (false, true));
    assert_eq!(got, Ok(Root::Rsdt));
    assert_eq!(r.did, ["xsdt", "fresh", "rsdt"], "nothing the XSDT left is kept");
    assert_eq!(r.said, [(XSDT_NOT_READ, Refused::Xsdt)]);
}

#[test]
fn with_no_xsdt_named_the_rsdt_is_read_and_nothing_said() {
    let (got, r) = run((false, true), (true, true));
    assert_eq!(got, Ok(Root::Rsdt));
    assert_eq!(r.did, ["rsdt"]);
    assert!(r.said.is_empty());
}

#[test]
fn neither_reading_reads_no_table_and_answers_the_last_refusal() {
    let (got, r) = run((true, true), (false, false));
    assert_eq!(got, Err(Refused::Rsdt), "the RSDT's refusal, the last");
    assert_eq!(r.did, ["xsdt", "fresh", "rsdt"]);
    assert_eq!(r.said, [(XSDT_NOT_READ, Refused::Xsdt), (NO_ROOT, Refused::Rsdt)]);
}

#[test]
fn an_xsdt_that_does_not_read_with_no_rsdt_named_answers_its_own_refusal() {
    let (got, r) = run((true, false), (false, true));
    assert_eq!(got, Err(Refused::Xsdt));
    assert_eq!(r.did, ["xsdt", "fresh"]);
    assert_eq!(r.said, [(XSDT_NOT_READ, Refused::Xsdt), (NO_ROOT, Refused::Xsdt)]);
}

#[test]
fn an_rsdp_naming_neither_reads_nothing_and_answers_no_root() {
    let (got, r) = run((false, false), (true, true));
    assert_eq!(got, Err(Refused::NoRoot));
    assert!(r.did.is_empty(), "no table touched");
    assert_eq!(r.said, [(NO_ROOT, Refused::NoRoot)]);
}

#[test]
fn an_rsdt_that_does_not_read_alone_is_said_once() {
    let (got, r) = run((false, true), (true, false));
    assert_eq!(got, Err(Refused::Rsdt));
    assert_eq!(r.said, [(NO_ROOT, Refused::Rsdt)]);
}

/// The boot reads its root through the pick, names both tables from the
/// RSDP, makes the registry fresh the one way, and on no root reads no
/// table and is left to try again.
#[test]
fn the_boot_takes_the_pick_as_it_is() {
    const INIT: &str = include_str!("../../../../src/arch/x86_64/acpi/parser/init.rs");
    for line in [
        "let names = [rsdp.has_xsdt(), rsdp.rsdt_address() != 0];",
        "let none = AcpiError::NoRootTable;",
        "pick(&mut registry, names, none, &mut read, &mut fresh, &mut say)",
        "Root::Xsdt => parse_xsdt(r, rsdp.xsdt_address),",
        "Root::Rsdt => parse_rsdt(r, rsdp.rsdt_address() as u64),",
    ] {
        assert!(INIT.contains(line), "{line}");
    }
    let failed = &INIT[INIT.find("if let Err(e) = pick(").unwrap()..];
    let failed = &failed[..failed.find("\n    }").unwrap()];
    assert!(
        failed.contains("INITIALIZED.store(false, Ordering::SeqCst);")
            && failed.contains("return Err(e);")
    );
    assert_eq!(INIT.matches("TableRegistry::new()").count(), 2, "fresh, and the first");
}
