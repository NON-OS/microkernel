// NONOS Operating System (AGPL-3.0-or-later)
//! Kernel tree edges: short buffers refused, and the tree of a real machine, when
//! `NONOS_APPLE_ADT` names one, read back by the finders of the kernel.

use super::*;

#[test]
fn a_buffer_too_small_is_refused() {
    let m = machine_of(&m5());
    let len = tree_for(&m).len();
    for short in [0, 40, 56, len / 2, len - 1] {
        let (mut out, mut strings) = (vec![0u8; short], vec![0u8; 1024]);
        assert!(kernel_tree::write(&m, &PLAN, &mut out, &mut strings).is_err(), "{short} bytes");
    }
}

#[test]
fn a_real_machine_tree_when_one_is_given() {
    let Some(path) = std::env::var_os("NONOS_APPLE_ADT") else {
        return;
    };
    let blob = std::fs::read(path).unwrap();
    let m = machine_of(&blob);
    let tree = tree_for(&m);
    let fdt = Fdt::from_bytes(&tree).expect("the kernel accepts the tree written for the machine");
    let mut ids = [0u64; 32];
    let n = cpus::find(&fdt, &mut ids).unwrap();
    assert_eq!(n, m.cpu_count);
    let found = aic::find(&fdt).unwrap().unwrap();
    assert_eq!(found.core.0, m.aic.base);
    println!(
        "kernel tree: {} bytes, {n} CPUs {:x?}, AIC {:?}",
        tree.len(),
        &ids[..n],
        found.version
    );
}

#[test]
fn a_range_that_ends_with_the_last_page_of_all_is_reserved_to_there() {
    let m = machine_of(&m5());
    for last in [!0xfff, u64::MAX] {
        let mut plan = PLAN;
        plan.cuts[..2].copy_from_slice(&[0x0100_0f2e_c000, last]);
        let (mut out, mut strings) = (vec![0u8; 16384], vec![0u8; 1024]);
        let len = kernel_tree::write(&m, &plan, &mut out, &mut strings).unwrap();
        let mut kept = [(0u64, 0u64); 4];
        let n = Fdt::from_bytes(&out[..len]).unwrap().reserved_memory(&mut kept).unwrap();
        assert_eq!(kept[..n].last(), Some(&(0x0100_0f2e_c000, u64::MAX - 0x0100_0f2e_c000)));
    }
}
