// NONOS Operating System (AGPL-3.0-or-later)
//! Which memory type an aarch64 leaf names, read from the entry's AttrIndx
//! and SH bits as the walker reads them, against the MAIR slot table.

use crate::arch::aarch64::mmu::MemoryType;
use crate::descriptor::aarch64::leaf;
use crate::descriptor::flags::{DEVICE, NO_CACHE, PRESENT, USER, WRITABLE, WRITE_THROUGH};

const PA: u64 = 0x4100_0000;
const SH: u64 = 0b11 << 8;

fn attr(entry: u64) -> u64 {
    (entry >> 2) & 0b111
}

#[test]
fn registers_are_device_and_uncached_ram_is_normal_non_cacheable() {
    let base = PRESENT | WRITABLE | USER;
    let cases = [
        (0, MemoryType::NormalWB),
        (NO_CACHE, MemoryType::NormalNC),
        (WRITE_THROUGH, MemoryType::NormalNC),
        (NO_CACHE | WRITE_THROUGH, MemoryType::NormalNC),
        (DEVICE, MemoryType::DeviceNGnRnE),
        (NO_CACHE | WRITE_THROUGH | DEVICE, MemoryType::DeviceNGnRnE),
    ];
    for (asked, want) in cases {
        let entry = leaf(PA, base | asked);
        assert_eq!(attr(entry), want.attr_index(), "{asked:#x}");
    }
}

/// A driver's write-combined page is PWT alone (map_user_mmio.rs): on
/// aarch64 the slot it names is Normal Non-cacheable in MAIR_EL1 (0x44,
/// DDI 0487, MAIR_EL1), which gathers stores where Device memory may not.
#[test]
fn a_write_combined_page_names_the_non_cacheable_slot_of_mair() {
    let entry = leaf(PA, PRESENT | WRITABLE | USER | WRITE_THROUGH);
    let named = MemoryType::ALL.iter().find(|t| t.attr_index() == attr(entry));
    assert_eq!(named.map(|t| t.mair_attr()), Some(0x44));
}

#[test]
fn only_normal_memory_carries_a_shareability() {
    assert_eq!(leaf(PA, PRESENT | NO_CACHE) & SH, SH, "Normal NC, inner shareable");
    assert_eq!(leaf(PA, PRESENT) & SH, SH);
    assert_eq!(leaf(PA, PRESENT | DEVICE) & SH, 0, "Device memory leaves SH to the architecture");
}

#[test]
fn device_does_not_reach_the_x86_entry_as_anything_but_an_ignored_bit() {
    // x86 takes NO_CACHE as PCD; bit 52 is one the processor ignores.
    let x = crate::descriptor::x86_64::leaf(PA, PRESENT | NO_CACHE | DEVICE);
    assert_eq!(x & 0xfff, PRESENT | NO_CACHE);
    assert_eq!(x & DEVICE, DEVICE);
    assert_eq!(DEVICE, 1 << 52);
}

/// What a reprotect reads back from a leaf (descriptor `memory_type`), on
/// both architectures: a leaf rebuilt from it has the type it had.
#[test]
fn the_memory_type_of_a_leaf_reads_back_to_the_same_type() {
    use crate::descriptor::aarch64::read::memory_type;
    let base = PRESENT | WRITABLE | USER;
    for asked in [0, NO_CACHE, WRITE_THROUGH, NO_CACHE | WRITE_THROUGH, DEVICE, NO_CACHE | DEVICE] {
        let entry = leaf(PA, base | asked);
        let again = leaf(PA, base | memory_type(entry));
        assert_eq!(attr(again), attr(entry), "{asked:#x}");
        let x = crate::descriptor::x86_64::leaf(PA, base | asked);
        assert_eq!(crate::descriptor::x86_64::memory_type(x), asked, "{asked:#x}");
    }
    assert_eq!(memory_type(leaf(PA, base | DEVICE)), DEVICE | NO_CACHE);
    assert_eq!(memory_type(leaf(PA, base)), 0);
}
