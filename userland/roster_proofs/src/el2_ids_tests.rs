// NONOS Operating System (AGPL-3.0-or-later)
//! What EL1 reads as MIDR_EL1 and MPIDR_EL1 after the drop from EL2: the
//! values of VPIDR_EL2 and VMPIDR_EL2, which each CPU has to write itself.

use std::fs;

fn asm(file: &str) -> Vec<String> {
    let src = fs::read_to_string(format!("../../src/arch/aarch64/asm/{file}")).unwrap();
    let code = src.lines().filter(|l| l.starts_with(' ') || l.starts_with('.') || l.contains(':'));
    code.map(|l| l.split("/*").next().unwrap().split_whitespace().collect::<Vec<_>>().join(" "))
        .filter(|l| !l.is_empty())
        .collect()
}

#[test]
fn the_drop_gives_el1_the_ids_of_the_cpu_it_runs_on() {
    let code = asm("el2.h");
    let at = |line: &str| code.iter().position(|l| l == line).unwrap_or_else(|| panic!("{line}"));
    for (read, write) in
        [("mrs x9, midr_el1", "msr vpidr_el2, x9"), ("mrs x9, mpidr_el1", "msr vmpidr_el2, x9")]
    {
        // Side by side, so x9 still holds what was read.
        assert_eq!(code[at(write) - 1], read);
        assert!(at(".macro drop_from_el2") < at(write) && at(write) < at("eret"));
    }
}

#[test]
fn every_entry_that_may_come_in_at_el2_takes_the_drop() {
    for (file, entry) in [
        ("start.S", "_start:"),
        ("start.S", "_aarch64_secondary_start:"),
        ("suspend.S", "_aarch64_resume_start:"),
    ] {
        let code = asm(file);
        let from = code.iter().position(|l| l == entry).unwrap();
        let drop = code[from..].iter().position(|l| l == "drop_from_el2").expect(entry);
        let stack = code[from..].iter().position(|l| l.starts_with("mov sp"));
        assert!(stack.is_none_or(|stack| drop < stack), "{entry}");
    }
}

/// Out of reset every field holds an unknown value, so a register read, changed
/// and written back keeps what nobody chose.
#[test]
fn the_drop_writes_each_el2_register_whole() {
    let code = asm("el2.h");
    for line in ["msr vttbr_el2, xzr", "msr cnthctl_el2, x9", "msr cntvoff_el2, xzr"] {
        assert_eq!(code.iter().filter(|l| l.ends_with(line)).count(), 1, "{line}");
    }
    let el2 =
        |reg: &&str| reg.ends_with("_el2") || reg.starts_with("S3_4_") || reg.starts_with("S3_5_");
    let reads = code.iter().filter_map(|l| l.split("mrs ").nth(1)?.split(", ").nth(1)).filter(el2);
    let reads: std::collections::BTreeSet<&str> = reads.collect();
    // HCR_EL2 to learn E2H; ICC_SRE_EL2, whose other bits only bypass a GIC
    // this kernel turns on; and the timer enables of Apple, whose other bits
    // have no source to write them from.
    assert!(reads.into_iter().eq(["S3_4_C12_C9_5", "S3_5_C15_C1_3", "hcr_el2"]));
}
