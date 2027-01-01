// NONOS Operating System (AGPL-3.0-or-later)
//! Memory lent to a coprocessor from a window past 40 bits, as the `vm-base`
//! of its DART gives it, through the IOMMU contract of the kernel, its DART
//! set and its frames: written, read back by the device, and taken back.

use crate::apple::coproc_memory::CoprocMemory;
use crate::apple::coproc_memory_kernel::{DomainSpace, RunFrames};
use crate::dart::geometry::{ENTRIES, PAGE};
use crate::dart::pte;
use crate::dart::regs::*;
use crate::dma_bench::*;
use crate::memory::iommu::{DeviceAddress, IommuDomain};

const VM_BASE: u64 = 0x100_0000_4000;

/// What the device reads at `iova`: the three levels of a four-level stream
/// walked from its TTBR alone, 11 bits of the address each.
fn seen(iova: u64, len: usize) -> Option<Vec<u8>> {
    assert_eq!(regs().get(tcr(DART.1)), TCR_TRANSLATE_ENABLE | TCR_FOUR_LEVEL);
    let root = regs().get(ttbr(DART.1));
    assert_eq!(root & TTBR_VALID, TTBR_VALID);
    let mut at = u64::from(root >> TTBR_ADDR_FIELD_SHIFT) << TTBR_SHIFT;
    for shift in [36, 25, 14] {
        let table = ram::<[u64; ENTRIES]>(at)?;
        // SAFETY: a table of this thread, which nobody writes meanwhile.
        let e = unsafe { (*table)[(iova >> shift) as usize % ENTRIES] };
        at = pte::valid(e).then(|| pte::target(e))?;
    }
    let bytes = ram_span(at, len as u64)?;
    // SAFETY: `len` bytes inside the RAM of this thread, as for the table.
    Some(unsafe { core::slice::from_raw_parts(bytes, len) }.to_vec())
}

/// Memory lent from VM_BASE up, by a DART that takes addresses of `bits`.
fn memory(bits: u32) -> CoprocMemory<DomainSpace, RunFrames> {
    params(42 << 24 | bits << 16);
    let domain = IommuDomain::allocate().unwrap();
    domain.attach_device(DeviceAddress::dart(DART.0, DART.1)).unwrap();
    CoprocMemory::new(DomainSpace(domain), RunFrames, (VM_BASE, 1 << 41)).unwrap()
}

#[test]
fn bytes_lent_from_a_forty_one_bit_window_are_read_there_and_come_back() {
    alone(|| {
        let mut memory = memory(41);
        let bytes: Vec<u8> = (0..PAGE + 9).map(|i| i as u8).collect();
        let at = memory.lend(&bytes).expect("lent");
        assert_eq!(at, VM_BASE);
        for (page, part) in bytes.chunks(PAGE as usize).enumerate() {
            assert_eq!(seen(at + page as u64 * PAGE, part.len()), Some(part.to_vec()));
        }
        assert_eq!(seen(at & 0xff_ffff_ffff, 1), None, "no alias below 40 bits");
        assert_eq!((memory.stop(), seen(at, 1)), (0, None));
        drop(memory);
        assert_eq!((frames_out(), stream_on()), (0, false));
    });
}

#[test]
fn a_dart_of_forty_bits_lends_nothing_there_and_holds_nothing() {
    alone(|| {
        let mut memory = memory(40);
        assert_eq!(memory.lend(&[1]), None);
        assert_eq!(memory.stop(), 0);
        drop(memory);
        assert_eq!((frames_out(), stream_on()), (0, false));
    });
}
