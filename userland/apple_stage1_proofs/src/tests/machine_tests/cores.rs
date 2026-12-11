// NONOS Operating System (AGPL-3.0-or-later)
//! Core rules: exactly one running core, at most `MAX_CPUS`, a named SoC, and
//! a real machine when `NONOS_APPLE_ADT` names one.

use super::*;

#[test]
fn exactly_one_core_must_be_running() {
    let mut t = m5_tree();
    set(at(&mut t, &["cpus", "cpu0"]), "state", strs(&["running"]));
    assert_eq!(read(&t).err(), Some(MachineError::BadCpus));
    let mut t = m5_tree();
    set(at(&mut t, &["cpus", "cpu6"]), "state", strs(&["waiting"]));
    assert_eq!(read(&t).err(), Some(MachineError::BadCpus));
    let mut t = m5_tree();
    at(&mut t, &["cpus", "cpu6"]).props.retain(|p| p.0 != "cpu-impl-reg");
    assert_eq!(read(&t).err(), Some(MachineError::BadCpus));
    let mut t = m5_tree();
    at(&mut t, &["cpus"]).children.clear();
    assert_eq!(read(&t).err(), Some(MachineError::BadCpus));
}

#[test]
fn more_cores_than_kept_are_refused() {
    let mut t = m5_tree();
    let cpus = at(&mut t, &["cpus"]);
    let proto = || {
        node(
            "cpuN",
            vec![("reg", u32v(0x7)), ("cpu-impl-reg", u64s(&[0x2_1000_0000, 0x9010]))],
            vec![],
        )
    };
    while cpus.children.len() < machine::MAX_CPUS {
        cpus.children.push(proto());
    }
    assert!(read(&t).is_ok(), "exactly MAX_CPUS");
    at(&mut t, &["cpus"]).children.push(proto());
    assert_eq!(read(&t).err(), Some(MachineError::BadCpus));
}

#[test]
fn the_soc_must_be_named() {
    let mut t = m5_tree();
    set(at(&mut t, &["arm-io"]), "compatible", strs(&["arm-io"]));
    assert_eq!(read(&t).err(), Some(MachineError::NoChip));
    let mut t = m5_tree();
    set(at(&mut t, &["arm-io"]), "compatible", strs(&["arm-io,txyz"]));
    assert_eq!(read(&t).err(), Some(MachineError::NoChip));
}

#[test]
fn a_real_machine_when_one_is_given() {
    let Some(path) = std::env::var_os("NONOS_APPLE_ADT") else {
        return;
    };
    let blob = std::fs::read(path).expect("NONOS_APPLE_ADT names a readable file");
    let adt = Adt::new(&blob).unwrap();
    let m = machine::read(&adt).expect("the machine is described");
    let boot: Vec<_> = m.cpus[..m.cpu_count].iter().flatten().filter(|c| c.boot).collect();
    assert_eq!(boot.len(), 1);
    println!(
        "t{:x}: dram {:#x}+{:#x}, AIC{} {:#x}+{:#x} event {:#x}, pmgr {:#x}, uart {:?}, {} cores, boot mpidr {:#x}",
        m.chip, m.dram_base, m.dram_size, m.aic.revision, m.aic.base, m.aic.size, m.aic.event, m.pmgr.0,
        m.uart, m.cpu_count, boot[0].mpidr
    );
}
