// NONOS Operating System (AGPL-3.0-or-later)
//! Numbers the stage shares with something outside it: the registers of the
//! SPMI controller, and those of ELF, UEFI, the device tree and the timers.
//! The other tests name them by the constants of the stage, and would follow
//! a wrong one.

use super::kernel_tree_tests::PLAN;
use crate::adt::Adt;
use crate::arch::fdt::parser::Fdt;
use crate::fixture::{bytes, m5_tree};
use crate::kernel_load_elf_fields as elf;
use crate::{kernel_tree, machine, mmu, ram_map, relocate, spmi_read, start};

#[test]
fn the_registers_of_the_spmi_controller() {
    use spmi_read::*;
    assert_eq!((STATUS, COMMAND, REPLY, EVENT), (0x200, 0x210, 0x220, 0x620));
    assert_eq!((COMMANDS_EMPTY, REPLIES_EMPTY, REPLIED), (0x4000, 0x4000_0000, 1));
    assert_eq!(WINDOW_LEN, 0x624);
}

/// AsahiLinux/m1n1, src/smp.c: bit 0 locks the entry of a core, which is
/// 4 KiB aligned.
#[test]
fn the_fields_of_the_reset_address_of_a_core() {
    assert_eq!((start::RVBAR_LOCK, start::RVBAR_ADDR), (1, 0xffff_ffff_f000));
}

/// ELF-64 and its supplement for the Arm 64-bit architecture.
#[test]
fn the_numbers_of_elf() {
    assert_eq!((elf::ET_EXEC, elf::ET_DYN, elf::EM_AARCH64), (2, 3, 0xb7));
    assert_eq!((elf::PT_LOAD, elf::PF_X, elf::PF_W, elf::PHENT), (1, 1, 2, 56));
    assert_eq!(relocate::R_AARCH64_RELATIVE, 0x403);
    assert_eq!(elf::UPPER_HALF_BASE, 0xffff_8000_0000_0000);
}

/// UEFI, EFI_MEMORY_TYPE and the attribute EFI_MEMORY_WB.
#[test]
fn the_memory_types_of_uefi() {
    assert_eq!((ram_map::RESERVED, ram_map::LOADER_DATA, ram_map::CONVENTIONAL), (0, 2, 7));
    assert_eq!(ram_map::WB, 8);
}

/// The attribute byte MAIR gives the index a descriptor names.
#[test]
fn a_gigabyte_of_registers_is_device_memory_and_one_of_ram_is_not() {
    let attribute = |ram| mmu::MAIR >> (8 * (mmu::block(1 << 40, ram) >> 2 & 7)) & 0xff;
    assert_eq!((attribute(false), attribute(true)), (0x00, 0xff));
}

/// The Devicetree Specification, 5.2, and the timer binding of the AIC.
#[test]
fn the_header_of_the_tree_and_the_interrupts_of_its_timer() {
    let blob = bytes(&m5_tree());
    let m = machine::read(&Adt::new(&blob).unwrap()).unwrap();
    let (mut out, mut strings) = (vec![0u8; 16384], vec![0u8; 1024]);
    let len = kernel_tree::write(&m, &PLAN, &mut out, &mut strings).unwrap();
    let word = |b: &[u8], i: usize| u32::from_be_bytes(b[4 * i..4 * i + 4].try_into().unwrap());
    assert_eq!((word(&out, 0), word(&out, 5), word(&out, 6)), (0xd00d_feed, 17, 16));
    let fdt = Fdt::from_bytes(&out[..len]).unwrap();
    let timer = fdt.nodes().flatten().find(|n| n.name == b"timer").unwrap();
    let says = fdt.property(&timer, b"interrupts").unwrap().unwrap().data;
    let all: Vec<u32> = (0..says.len() / 4).map(|i| word(says, i)).collect();
    // A FIQ, which one, active high.
    assert_eq!(all, [1, 2, 4, 1, 2, 4, 1, 3, 4, 1, 0, 4]);
}
