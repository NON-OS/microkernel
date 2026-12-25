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

//! A table the boot leans on that gives nothing is said on serial, once,
//! with what stands in for it; a table that reads is not.

use crate::arch::x86_64::acpi::parser::other::missing::{
    lines, Read, BAD_SUM_KEPT, NO_HPET, NO_MADT, NO_MCFG, NO_ROOT, NO_RSDP, NO_SLIT, NO_SRAT,
    PCCT_IS, RSDP_HINT_NOT_READ, SPCR_IS, XSDT_NOT_READ,
};
use alloc::vec::Vec;

const ALL: Read = Read { mcfg: true, hpet: true, srat: true, slit: true };

fn said(r: Read) -> Vec<&'static str> {
    lines(r).collect()
}

#[test]
fn a_machine_whose_tables_all_read_hears_nothing() {
    assert!(said(ALL).is_empty());
}

#[test]
fn no_mcfg_says_config_goes_through_the_ports() {
    assert_eq!(said(Read { mcfg: false, ..ALL }), [NO_MCFG]);
    assert!(NO_MCFG.contains("I/O ports") && NO_MCFG.contains("first PCI segment"));
}

#[test]
fn no_hpet_says_which_clock_keeps_time() {
    assert_eq!(said(Read { hpet: false, ..ALL }), [NO_HPET]);
    assert!(NO_HPET.contains("processor") && NO_HPET.contains("PIT timer"));
}

#[test]
fn no_srat_is_one_memory_node_and_no_slit_line_beside_it() {
    assert_eq!(said(Read { srat: false, slit: false, ..ALL }), [NO_SRAT]);
    assert!(NO_SRAT.ends_with("all memory is treated as one bank"));
}

#[test]
fn an_srat_without_a_slit_says_no_distance_is_known() {
    assert_eq!(said(Read { slit: false, ..ALL }), [NO_SLIT]);
}

#[test]
fn a_machine_with_none_of_them_hears_each_once_in_boot_order() {
    let none = Read { mcfg: false, hpet: false, srat: false, slit: false };
    assert_eq!(said(none), [NO_MCFG, NO_HPET, NO_SRAT]);
}

#[test]
fn every_line_names_its_table_under_the_acpi_tag() {
    for (line, sig) in [(NO_MCFG, "MCFG"), (NO_HPET, "HPET"), (NO_SRAT, "SRAT"), (NO_SLIT, "SLIT")]
    {
        assert!(line.starts_with("[ACPI] no ") && line.contains(sig), "{line}");
    }
}

#[test]
fn a_root_table_that_does_not_read_is_said_and_so_is_the_last() {
    assert!(XSDT_NOT_READ.contains("(XSDT) does not read") && XSDT_NOT_READ.contains("(RSDT)"));
    assert!(NO_ROOT.contains("XSDT or RSDT") && NO_ROOT.ends_with("no firmware table is read"));
}

#[test]
fn an_rsdp_that_does_not_read_is_said_and_so_is_none_at_all() {
    assert!(RSDP_HINT_NOT_READ.contains("(RSDP)") && RSDP_HINT_NOT_READ.contains("low memory"));
    assert!(NO_RSDP.contains("(RSDP) found") && NO_RSDP.ends_with("no firmware table is read"));
}

/// Words only a firmware engineer knows are not left bare: each table is
/// named beside what it is, and no line leans on a register or a timer
/// by its acronym alone.
#[test]
fn no_line_leans_on_words_a_person_would_not_know() {
    let all =
        [NO_MCFG, NO_HPET, NO_SRAT, NO_SLIT, RSDP_HINT_NOT_READ, NO_RSDP, XSDT_NOT_READ, NO_ROOT];
    for line in all {
        for word in ["TSC", "CPUID", "APIC", "AML", "0xCF8", "node", "segment 0"] {
            assert!(!line.contains(word), "{line}: {word}");
        }
    }
}

#[test]
fn a_table_kept_on_a_bad_sum_says_why_and_the_rest_say_what_they_are() {
    assert!(BAD_SUM_KEPT.starts_with(": its bytes do not add up"), "{BAD_SUM_KEPT}");
    assert!(BAD_SUM_KEPT.contains("refusing it would lose"));
    assert!(PCCT_IS.starts_with("[ACPI] PCCT (") && PCCT_IS.contains("mailboxes"));
    assert!(SPCR_IS.starts_with("[ACPI] SPCR (") && SPCR_IS.contains("serial console"));
}

/// No MADT that reads: the boot says so once, naming the table, that one
/// processor runs and that devices wired to the interrupt router get none,
/// the router named beside its acronym. parse_madt answers whether there
/// was a table to read, false for one not listed or not mapped, and the
/// boot says the line on that answer alone.
#[test]
fn no_madt_says_one_processor_runs_and_wired_devices_go_unheard() {
    assert!(NO_MADT.starts_with("[ACPI] no MADT table that reads: "), "{NO_MADT}");
    assert!(NO_MADT.contains("one processor runs"), "{NO_MADT}");
    assert!(NO_MADT.contains("interrupt router (I/O APIC) get no interrupts"), "{NO_MADT}");
    assert_eq!(NO_MADT.matches("APIC").count(), 1, "the acronym only beside its words");
    const PARSE: &str = include_str!("../../../../src/arch/x86_64/acpi/parser/madt/parse.rs");
    let body = &PARSE[PARSE.find("pub fn parse_madt(").unwrap()..];
    let body = &body[..body.find("\n}\n").unwrap()];
    assert!(body.contains("pub fn parse_madt(registry: &mut TableRegistry) -> bool {"));
    assert!(body.contains("registry.tables.get(&SIG_MADT) else { return false };"), "not listed");
    assert!(body.contains("directmap(phys) else { return false };"), "not mapped");
    assert!(body.trim_end().ends_with("true"), "read: true");
    const INIT: &str = include_str!("../../../../src/arch/x86_64/acpi/parser/init.rs");
    let said =
        "if !parse_madt(&mut registry) {\n        crate::log_warn!(\"{}\", missing::NO_MADT);";
    assert!(INIT.contains(said), "said when there was none");
}

/// The power button whose interrupts are not routed says so in plain words
/// and what to use instead, naming no register.
#[test]
fn an_unrouted_power_button_says_what_to_use_instead() {
    const ROUTE: &str = include_str!("../../../../src/arch/init_broker_irq_routing.rs");
    let line = "[ACPI] power button: not armed, as device interrupts are not routed; use Power Off in the desktop's menu";
    assert!(ROUTE.contains(line));
    assert!(!ROUTE.contains("PWRBTN_EN stays clear"), "no register named");
}
