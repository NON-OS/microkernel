// NONOS Operating System (AGPL-3.0-or-later)
//! The PLIC found where the riscv64 virt board of QEMU puts it: under /soc, two
//! levels down, with the two address of the soc node and two size cells. The
//! fixture is the tree QEMU 8.2 itself wrote (`-M virt,dumpdtb=...`, with
//! `-cpu rv64,zkr=true -m 512`); before the finder read every depth it
//! found no PLIC in it, and the boot routed no device interrupt.

use super::parser::Fdt;
use super::plic::find;

const VIRT: &[u8] = include_bytes!("../../../fixtures/qemu-8.2-virt-rv64-zkr.dtb");

#[test]
fn the_virt_boards_plic_is_found_under_soc() {
    let fdt = Fdt::from_bytes(VIRT).expect("QEMU's tree parses");
    let plic = find(&fdt).expect("the walk reads").expect("a PLIC is found");
    assert_eq!(plic.base, 0x0C00_0000);
}

#[test]
fn every_cut_of_the_tree_is_read_or_refused() {
    for len in 0..VIRT.len() {
        if let Ok(fdt) = Fdt::from_bytes(&VIRT[..len]) {
            let _ = find(&fdt);
        }
    }
}
