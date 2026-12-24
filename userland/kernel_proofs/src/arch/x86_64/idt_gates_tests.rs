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

//! The gates of the IDT every CPU loads, `IDT` of src/interrupts/idt, read
//! from the source as it ships. The CPU takes a trap from ring 3 onto the
//! kernel stack of the TSS, or onto an IST stack the gate names, never onto
//! the stack the program left: so a trap with a bad user stack still lands
//! in the kernel, which ends that program alone. These tests hold the
//! system call to the one gate a program may call, the six faults that may
//! come on a broken stack to their IST stacks, and every IST index a gate
//! names to a slot the TSS of each CPU fills, beside the kernel stack.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../src")
}

/// The source of `rel` under src/, with the white space taken out so a
/// wrapped call reads as one.
fn flat(rel: &str) -> String {
    let p = root().join(rel);
    let s = std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
    s.chars().filter(|c| !c.is_whitespace()).collect()
}

fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(dir).expect("a source dir") {
        let p = e.expect("an entry").path();
        if p.is_dir() {
            walk(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

/// Each call of `method` in the code of `src` (line comments dropped), with
/// the gate it is chained on: the text back to the statement before it.
fn calls(src: &str, method: &str) -> Vec<(String, String)> {
    let code: String = src
        .lines()
        .map(|l| l.split_once("//").map_or(l, |(c, _)| c))
        .collect::<Vec<_>>()
        .concat()
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect();
    let needle = format!(".{method}(");
    let mut out = Vec::new();
    let mut from = 0;
    while let Some(at) = code[from..].find(&needle) {
        let at = from + at;
        let start = code[..at].rfind([';', '{', '}']).map_or(0, |i| i + 1);
        let gate = code[start..].split_once(".set_").map_or("", |(g, _)| g).to_string();
        let arg_start = at + needle.len();
        let arg = code[arg_start..].split_once(')').expect("a closed call").0.to_string();
        out.push((gate, arg));
        from = arg_start;
    }
    out
}

/// Every call of `method` under src/ but the table of src/arch/x86_64/idt,
/// which no boot path loads, by file.
fn calls_in_src(method: &str) -> Vec<(String, String, String)> {
    let mut files = Vec::new();
    walk(&root(), &mut files);
    files.sort();
    let dormant = root().join("arch/x86_64/idt");
    files
        .iter()
        .filter(|f| !f.starts_with(&dormant))
        .flat_map(|f| {
            let rel = f.strip_prefix(root()).expect("under src").display().to_string();
            let src = std::fs::read_to_string(f).expect("source");
            calls(&src, method).into_iter().map(move |(g, a)| (rel.clone(), g, a))
        })
        .collect()
}

#[test]
fn the_tables_every_cpu_loads_are_built_where_these_tests_read() {
    let table = flat("interrupts/idt/table.rs");
    for part in ["table_trampolines::configure", "table_ist::configure", "table_irqs::configure"] {
        assert!(table.contains(part), "build_idt runs {part}");
    }
    assert!(flat("interrupts/idt/load.rs").contains("IDT.load();"));
    assert!(flat("smp/ap/bring_up_late.rs").contains("crate::interrupts::idt::load_idt();"));
}

#[test]
fn a_program_may_call_the_system_call_gate_alone() {
    let open = calls_in_src("set_privilege_level");
    assert_eq!(
        open,
        [(
            "interrupts/idt/table_irqs.rs".to_string(),
            "idt[vectors::VECTOR_SYSCALLasusize]".to_string(),
            "PrivilegeLevel::Ring3".to_string()
        )]
    );
    assert!(flat("interrupts/idt/vectors.rs").contains("pubconstVECTOR_SYSCALL:u8=0x80;"));
}

#[test]
fn a_fault_that_may_come_on_a_broken_stack_takes_a_stack_of_its_own() {
    let named: BTreeMap<String, String> = calls_in_src("set_stack_index")
        .into_iter()
        .map(|(file, gate, ist)| {
            assert_eq!(file, "interrupts/idt/table_ist.rs", "{gate}");
            (gate, ist)
        })
        .collect();
    let want: BTreeMap<String, String> = [
        ("idt.debug", "DEBUG_IST_INDEX"),
        ("idt.non_maskable_interrupt", "NMI_IST_INDEX"),
        ("idt.double_fault", "DF_IST_INDEX"),
        ("idt.general_protection_fault", "GP_IST_INDEX"),
        ("idt.page_fault", "PF_IST_INDEX"),
        ("idt.machine_check", "MC_IST_INDEX"),
    ]
    .into_iter()
    .map(|(g, i)| (g.to_string(), format!("gdt::{i}-1")))
    .collect();
    assert_eq!(named, want, "the crate's set_stack_index counts from 0");
}

#[test]
fn every_ist_a_gate_names_is_a_slot_the_tss_of_each_cpu_fills() {
    let gdt = flat("arch/x86_64/gdt/mod.rs");
    let slots: BTreeMap<String, u64> = flat("arch/x86_64/gdt/constants.rs")
        .split(';')
        .filter_map(|s| s.rsplit_once("pubconstIST_")?.1.split_once(":usize="))
        .filter_map(|(n, v)| Some((format!("IST_{n}"), v.parse().ok()?)))
        .collect();
    let init = flat("arch/x86_64/gdt/percpu_struct.rs");
    let filled =
        init.split_once("forslotin[").and_then(|(_, r)| r.split_once(']')).expect("the IST loop").0;
    let filled: Vec<&str> = filled.split(',').filter(|s| !s.is_empty()).collect();
    assert!(
        init.contains("self.tss.set_ist(slot,stacks.ist_top(slot))"),
        "the loop fills each slot"
    );
    assert!(
        init.contains("self.tss.set_rsp0(stacks.kernel_top())"),
        "ring 3 traps land on the kernel stack"
    );
    for (_, _, arg) in calls_in_src("set_stack_index") {
        let name =
            arg.strip_prefix("gdt::").and_then(|a| a.strip_suffix("-1")).expect("gdt::NAME - 1");
        let slot = gdt
            .split_once(&format!("pubconst{name}:u16="))
            .and_then(|(_, r)| r.split_once("asu16;"))
            .unwrap_or_else(|| panic!("{name} is a GDT slot"))
            .0;
        let n = slots.get(slot).unwrap_or_else(|| panic!("{slot} is a GDT constant"));
        assert!((1..=7).contains(n), "{slot} is a TSS slot");
        assert!(filled.contains(&slot), "{slot} is filled for each CPU");
    }
}

#[test]
fn the_reader_sees_a_wrapped_gate_and_skips_a_comment() {
    let src = "idt.page_fault\n    .set_handler_addr(x) // .set_stack_index(gdt::NO - 1)\n    \
               .set_stack_index(gdt::PF_IST_INDEX - 1);\n\
               idt[vectors::VECTOR_SYSCALL as usize]\n    .set_handler_addr(y)\n    \
               .set_privilege_level(PrivilegeLevel::Ring3);";
    assert_eq!(
        calls(src, "set_stack_index"),
        [("idt.page_fault".to_string(), "gdt::PF_IST_INDEX-1".to_string())]
    );
    assert_eq!(
        calls(src, "set_privilege_level"),
        [(
            "idt[vectors::VECTOR_SYSCALL as usize]".replace(' ', ""),
            "PrivilegeLevel::Ring3".to_string()
        )]
    );
}
