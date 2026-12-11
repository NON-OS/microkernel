// NONOS Operating System (AGPL-3.0-or-later)
//! A real ADT, when `NONOS_APPLE_ADT` names one: it parses, and its RAM, AIC
//! and CPU nodes read and translate.

use super::*;

/// A real tree, when `NONOS_APPLE_ADT` names a file holding one: the blob
/// iBoot hands over, or one rebuilt from `ioreg -p IODeviceTree -l` on the
/// machine. Skipped otherwise; the tree of no machine is kept in the repository.
#[test]
fn a_real_tree_when_one_is_given() {
    let Some(path) = std::env::var_os("NONOS_APPLE_ADT") else {
        return;
    };
    let blob = std::fs::read(path).expect("NONOS_APPLE_ADT names a readable file");
    let adt = Adt::new(&blob).expect("the tree parses");
    let chosen = adt.path("/chosen").expect("/chosen");
    let base = chosen.u64("dram-base").expect("dram-base");
    let size = chosen.u64("dram-size").expect("dram-size");
    assert!(size > 0 && base.checked_add(size).is_some());
    let aic = adt.path("/arm-io/aic").expect("/arm-io/aic");
    assert!(aic.prop("compatible").is_some());
    let (aic_pa, aic_len) =
        Lineage::<8>::of(&adt, "/arm-io/aic").unwrap().reg(0).expect("AIC reg translates");
    assert!(aic_len > 0);
    let mut cores = 0;
    for cpu in adt.path("/cpus").expect("/cpus").children() {
        let impl_reg =
            cpu.prop("cpu-impl-reg").expect("each CPU names its implementation registers");
        assert_eq!(impl_reg.len(), 16);
        cpu.u32("reg").expect("each CPU has a u32 reg");
        cores += 1;
    }
    assert!(cores > 0);
    println!("dram {base:#x}+{size:#x}, aic {aic_pa:#x}+{aic_len:#x}, {cores} cores");
}
