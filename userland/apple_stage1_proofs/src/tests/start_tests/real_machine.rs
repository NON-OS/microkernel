// NONOS Operating System (AGPL-3.0-or-later)
//! A start plan for every secondary core of a real machine, when
//! `NONOS_APPLE_ADT` names one.

use super::*;

#[test]
fn every_core_of_a_real_machine_has_a_plan() {
    let Some(path) = std::env::var_os("NONOS_APPLE_ADT") else {
        return;
    };
    let blob = std::fs::read(path).unwrap();
    let m = machine::read(&Adt::new(&blob).unwrap()).unwrap();
    for cpu in m.cpus[..m.cpu_count].iter().flatten().filter(|c| !c.boot) {
        let w = writes(&m, cpu, ENTRY, 0).unwrap();
        println!("mpidr {:#05x}: {:x?}", cpu.mpidr, w);
    }
}
