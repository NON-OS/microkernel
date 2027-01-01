// NONOS Operating System (AGPL-3.0-or-later)
//! Any bytes as the ELF of a kernel, or program headers of the input behind
//! a header the stage takes: it is read and placed without a panic; every
//! byte written comes from the image and goes inside the placed block, no
//! two segments over one another; the entry is in bytes of the file; and the
//! block lies in RAM, on 2 MiB, clear of every range in use.

#![no_main]

use apple_stage1_proofs::kernel_load::{place_in, read, writes, BLOCK, MAX_KERNEL_SIZE};
use libfuzzer_sys::fuzz_target;

const RAM: u64 = 0x100_0000_0000;
const RAM_END: u64 = RAM + (4 << 30);
/// Program headers of 56 bytes, behind a header of 64.
const TABLE: usize = 64;
const PHENT: usize = 56;

/// The input as program headers and what they name, each field kept small
/// enough to lie in a file of this size, behind a header the stage takes.
fn headed(data: &[u8]) -> Vec<u8> {
    let count = data.len().min(4 * PHENT) / PHENT;
    let mut b = vec![0u8; TABLE];
    b[..6].copy_from_slice(b"\x7fELF\x02\x01");
    b[16..20].copy_from_slice(&[3, 0, 183, 0]);
    b[32] = TABLE as u8;
    b[54] = PHENT as u8;
    b[56] = count as u8;
    b.extend(data);
    for ph in b[TABLE..].chunks_exact_mut(PHENT).take(count) {
        let flags = ph[4] & 7;
        ph[..8].copy_from_slice(&[1, 0, 0, 0, flags, 0, 0, 0]);
        for field in ph[8..48].chunks_exact_mut(8) {
            field[3..].fill(0);
        }
    }
    // The entry at the lowest byte of the first segment, the header there.
    let at = |b: &[u8], i: usize| u64::from_le_bytes(b[i..i + 8].try_into().unwrap());
    if count > 0 {
        let (offset, vaddr, paddr) = (at(&b, 72), at(&b, 80), at(&b, 88));
        b[24..32].copy_from_slice(&if paddr != 0 { paddr } else { vaddr }.to_le_bytes());
        if let Some(magic) = b.get_mut(offset as usize + 56..offset as usize + 60) {
            magic.copy_from_slice(b"ARM\x64");
        }
    }
    b
}

fuzz_target!(|data: &[u8]| {
    let Some((ranges, rest)) = data.split_first_chunk::<8>() else { return };
    let elf = if ranges[0] & 1 == 0 { headed(rest) } else { rest.to_vec() };
    let Ok(layout) = read(&elf) else { return };
    assert!(layout.footprint > 0 && layout.footprint <= MAX_KERNEL_SIZE);
    // Two ranges in use and a window, in steps of 16 MiB from the RAM base.
    let mib16 = |b: u8| RAM + (u64::from(b) << 24);
    let used = [(mib16(ranges[1]), u64::from(ranges[2]) << 20), (mib16(ranges[3]), 1 << 24)];
    let window = (ranges[0] & 2 != 0).then(|| (mib16(ranges[4]), mib16(ranges[5])));
    let top = mib16(ranges[6]);
    let Ok(p) = place_in(&layout, window, top, RAM, RAM_END, &used) else { return };
    let (low, high) = window.unwrap_or((top, RAM_END));
    assert!(p.block % BLOCK == 0 && p.block >= low && p.end <= high.min(RAM_END));
    assert!(p.load >= p.block && p.load + layout.footprint == p.end);
    assert!(used.iter().all(|&(at, len)| len == 0 || at >= p.end || at + len <= p.block));
    let mut ends = Vec::new();
    let mut entered = false;
    for (to, from, file, zero) in writes(&layout, &p) {
        assert!(from + file <= elf.len() as u64, "read past the image");
        assert!(to >= p.load && to + file + zero <= p.end, "written past the block");
        entered |= p.entry >= to && p.entry < to + file;
        ends.extend((file + zero > 0).then_some((to, to + file + zero)));
    }
    assert!(entered, "an entry outside the bytes of the file");
    ends.sort_unstable();
    assert!(ends.windows(2).all(|w| w[0].1 <= w[1].0), "two segments over one another");
});
