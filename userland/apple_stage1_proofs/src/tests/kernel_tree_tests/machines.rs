// NONOS Operating System (AGPL-3.0-or-later)
//! The tree of the M5 read back by the kernel: RAM, AIC3, CPUs and spin tables,
//! timer, no-map reserved memory and console; an AIC1 and a UART-less machine.

use super::*;

#[test]
fn the_kernel_finds_the_m5_the_stage_read() {
    let m = machine_of(&m5());
    let tree = tree_for(&m);
    let fdt = Fdt::from_bytes(&tree).expect("the kernel accepts the tree");

    let mut ram = [MemoryRange { base: 0, size: 0 }; 4];
    assert_eq!(memory::find(&fdt, &mut ram).unwrap(), 1);
    assert_eq!((ram[0].base, ram[0].size), (0x100_0000_0000, 24 << 30));

    let found = aic::find(&fdt).unwrap().unwrap();
    assert_eq!(found.version, AicVersion::V3);
    assert_eq!(found.core, (0x3_8100_0000, 0x1c_c000));
    assert_eq!(found.event, Some((0x3_8104_0000, 4)));

    let mut ids = [0u64; 8];
    let n = cpus::find(&fdt, &mut ids).unwrap();
    assert_eq!(&ids[..n], &[0x0, 0x100]);
    let mut release = [None; 8];
    let n = cpus::release_addresses(&fdt, &mut release).unwrap();
    assert_eq!(&release[..n], &[Some(PLAN.spin_table), Some(PLAN.spin_table + 8)]);

    let t = timer::find(&fdt).unwrap().expect("the timer is found");
    assert_eq!(t.nonsecure_phys_intid, 18, "the tick: EL1's physical timer, FIQ 2");
    assert_eq!(t.virtual_intid, 19);
    assert_eq!(t.hyp_phys_intid, 16);

    let mut reserved = [(0u64, 0u64); 4];
    let n = fdt.reserved_memory(&mut reserved).unwrap();
    assert_eq!(&reserved[..n], &[PLAN.reserved]);
    // Not even mapped: the parked cores' spin table must not gain a
    // cacheable alias the kernel could write through.
    let stage = fdt.find_path(b"/reserved-memory/nonos-stage1@10000000000").unwrap().unwrap();
    assert!(fdt.property(&stage, b"no-map").unwrap().is_some());

    let (console, _) = fdt.stdout().unwrap().expect("/chosen names the console");
    assert_eq!(fdt.mmio(&console, 0).unwrap(), Some((0x3_a520_0000, 0x4000)));
}

#[test]
fn an_aic1_machine_is_written_with_one_window() {
    let mut t = m5_tree();
    let a = at(&mut t, &["arm-io", "aic"]);
    set(a, "compatible", strs(&["aic,1"]));
    a.props.retain(|p| p.0 != "aic-iack-offset");
    let m = machine_of(&bytes(&t));
    let tree = tree_for(&m);
    let fdt = Fdt::from_bytes(&tree).unwrap();
    let found = aic::find(&fdt).unwrap().unwrap();
    assert_eq!(found.version, AicVersion::V1);
    assert_eq!(found.event, None);
}

#[test]
fn a_machine_without_a_uart_names_no_console() {
    let mut t = m5_tree();
    at(&mut t, &["arm-io"]).children.retain(|c| c.props[0].1 != b"uart0\0");
    let m = machine_of(&bytes(&t));
    assert!(m.uart.is_none());
    let tree = tree_for(&m);
    let fdt = Fdt::from_bytes(&tree).unwrap();
    assert!(fdt.stdout().unwrap().is_none());
}
