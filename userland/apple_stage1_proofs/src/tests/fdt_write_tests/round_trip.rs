// NONOS Operating System (AGPL-3.0-or-later)
//! The M5 tree of the writer read back by the parser of the kernel, property names
//! written once, and short buffers and unbalanced trees refused.

use super::*;

#[test]
fn the_kernel_reads_what_the_stage_writes() {
    let (mut out, mut strings) = (vec![0u8; 4096], vec![0u8; 512]);
    let len = m5_tree(&mut out, &mut strings).unwrap();
    let fdt = Fdt::from_bytes(&out[..len]).expect("the kernel accepts the tree");
    let mut ranges = [MemoryRange { base: 0, size: 0 }; 4];
    let n = memory::find(&fdt, &mut ranges).unwrap();
    assert_eq!(n, 1);
    assert_eq!((ranges[0].base, ranges[0].size), (DRAM, DRAM_SIZE));
    let found = aic::find(&fdt).unwrap().expect("the AIC is found by its fallback name");
    assert_eq!(found.version, AicVersion::V3);
    assert_eq!(found.core, (AIC, AIC_LEN));
    assert_eq!(found.event, Some((AIC_EVENT, 4)));
    assert_eq!(found.interrupt_cells, 3);
}

#[test]
fn names_are_written_once() {
    let (mut out, mut strings) = (vec![0u8; 4096], vec![0u8; 512]);
    let len = m5_tree(&mut out, &mut strings).unwrap();
    let size_strings = u32::from_be_bytes(out[32..36].try_into().unwrap()) as usize;
    let off = u32::from_be_bytes(out[12..16].try_into().unwrap()) as usize;
    let names = &out[off..off + size_strings];
    let count = names.split(|b| *b == 0).filter(|s| *s == b"#address-cells").count();
    assert_eq!(count, 1);
    assert_eq!(off + size_strings, len);
}

#[test]
fn every_short_buffer_is_refused() {
    let (mut out, mut strings) = (vec![0u8; 4096], vec![0u8; 512]);
    let len = m5_tree(&mut out, &mut strings).unwrap();
    for short in 0..len {
        let (mut o, mut s) = (vec![0u8; short], vec![0u8; 512]);
        assert_eq!(m5_tree(&mut o, &mut s).err(), Some(FdtWriteError::NoSpace), "{short} bytes");
    }
    let (mut o, mut s) = (vec![0u8; 4096], vec![0u8; 8]);
    assert_eq!(m5_tree(&mut o, &mut s).err(), Some(FdtWriteError::NoStringSpace));
}

#[test]
fn an_unbalanced_tree_is_refused() {
    let (mut out, mut strings) = (vec![0u8; 512], vec![0u8; 64]);
    let mut w = FdtWriter::new(&mut out, &mut strings).unwrap();
    w.begin_node("").unwrap();
    w.begin_node("open").unwrap();
    w.end_node().unwrap();
    assert_eq!(w.finish().err(), Some(FdtWriteError::Malformed));
    let (mut out, mut strings) = (vec![0u8; 512], vec![0u8; 64]);
    let mut w = FdtWriter::new(&mut out, &mut strings).unwrap();
    assert_eq!(w.end_node().err(), Some(FdtWriteError::Malformed));
    assert_eq!(
        w.prop_u32("x", 1).err(),
        Some(FdtWriteError::Malformed),
        "no property outside a node"
    );
    w.begin_node("").unwrap();
    assert_eq!(w.begin_node("a\0b").err(), Some(FdtWriteError::Malformed));
}
