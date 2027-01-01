// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

//! Any bytes as a flattened device tree, through the parser of the kernel and
//! every walker and finder the boot path calls. None panics or loops (a hang
//! is a libFuzzer timeout). An accepted blob is no larger than the input and
//! its memory reservation, structure and strings blocks lie inside it; every
//! node body and every property name and value lie inside the blocks
//! they were read from; no node is deeper than the depth limit; a finder
//! that fills the array of a caller never reports more entries than it holds.

#![no_main]

use fdt_proofs::arch::fdt::find::iommus::{iommus, Iommus};
use fdt_proofs::arch::fdt::find::{
    cpus, dart, framebuffer, gic, memory, msi, mtp, pci, psci, rtc, smc, smmu, timer, uart, wdt,
};
use fdt_proofs::arch::fdt::irq::{gic_edge, gic_intid};
use fdt_proofs::arch::fdt::limits::{MAX_BLOB, MAX_DEPTH};
use fdt_proofs::arch::fdt::{Fdt, NodeRef};
use libfuzzer_sys::fuzz_target;

fn inside(outer: &[u8], inner: &[u8]) -> bool {
    let (o, i) = (outer.as_ptr() as usize, inner.as_ptr() as usize);
    inner.is_empty() || (i >= o && i + inner.len() <= o + outer.len())
}

fn blocks(fdt: &Fdt, data: &[u8]) {
    assert!(fdt.blob.len() <= data.len() && fdt.blob.len() <= MAX_BLOB);
    assert!(inside(data, fdt.blob));
    for block in [fdt.rsvmap, fdt.structure, fdt.strings] {
        assert!(inside(fdt.blob, block), "a block outside the blob");
    }
}

fn node(fdt: &Fdt, n: &NodeRef) {
    assert!(n.body <= fdt.structure.len(), "a node body at {} past the structure", n.body);
    assert!(n.depth <= MAX_DEPTH, "a node {} deep", n.depth);
    assert!(inside(fdt.structure, n.name));
    for prop in fdt.properties(n).take(256).flatten() {
        assert!(inside(fdt.structure, prop.data), "a property value outside the structure");
        assert!(inside(fdt.strings, prop.name), "a property name outside the strings");
    }
    let _ = (fdt.own_cells(n), fdt.is_enabled(n), fdt.mmio(n, 0), fdt.interrupt_parent(n));
    let _ = (fdt.dma_window(n), fdt.chain(n).map(|c| c.as_slice().len()));
    if let Ok(Some(spec)) = fdt.interrupt(n, 0) {
        let _ = (gic_intid(spec.cells), gic_edge(spec.cells));
    }
    // Streams are kept whole: one to four, none twice, each on a node there is.
    if let Ok(Iommus::Streams { entries, count }) = iommus(fdt, n) {
        let named = &entries[..usize::from(count)];
        let given = fdt.property(n, b"iommus").unwrap().unwrap().data;
        assert_eq!(given.len(), named.len() * 8);
        assert!(!named.is_empty());
        for (i, e) in named.iter().enumerate() {
            assert!(!named[..i].contains(e) && fdt.by_phandle(e.0).is_ok());
            assert_eq!(given[i * 8..][..8], [e.0.to_be_bytes(), e.1.to_be_bytes()].concat());
        }
    }
    if let Ok(children) = fdt.children(n) {
        for child in children.take(256).flatten() {
            assert_eq!(child.depth, n.depth + 1);
            assert!(child.body <= fdt.structure.len());
        }
    }
}

fn finders(fdt: &Fdt) {
    let mut ranges = [memory::MemoryRange { base: 0, size: 0 }; 8];
    if let Ok(n) = memory::find(fdt, &mut ranges) {
        assert!(n <= ranges.len());
    }
    let mut ids = [0u64; 8];
    if let Ok(n) = cpus::find(fdt, &mut ids) {
        assert!(n <= ids.len());
    }
    let mut held = [(0u64, 0u64); 8];
    if let Ok(n) = fdt.reserved_memory(&mut held) {
        assert!(n <= held.len());
    }
    let _ = (uart::find(fdt), gic::find(fdt), timer::find(fdt), rtc::find(fdt));
    let _ = (pci::find(fdt), pci::interrupt_map(fdt), psci::find(fdt));
    let _ = (smmu::find(fdt), smmu::pci_iommu_map(fdt), msi::pci_msi_map(fdt));
    // Whatever DARTs a tree yields are ones the driver can program and a
    // device can name: a full window, a nonzero phandle, none twice.
    if let Ok(darts) = dart::find(fdt) {
        assert!(darts.count <= dart::MAX_DARTS);
        let all: Vec<_> = darts.iter().collect();
        assert_eq!(all.len(), darts.count);
        for (i, d) in all.iter().enumerate() {
            assert!(d.size >= dart::WINDOW_MIN && d.phandle != 0);
            assert!(all[..i].iter().all(|e| e.phandle != d.phandle));
        }
    }
    // MTP is taken whole: windows of the registers' size, a FIFO in range.
    if let Ok(Some(m)) = mtp::find(fdt) {
        assert!(m.mailbox.1 >= 0x840 && m.config.1 >= 8 && m.data.1 >= 0x30);
        assert!(m.fifo > 0 && m.fifo <= 0x1_0000 && m.dart != 0);
    }
    if let Some((base, len)) = mtp::range(fdt) {
        assert!(len > 0 && base.checked_add(len).is_some());
    }
    if let Ok(Some(w)) = smc::find(fdt) {
        assert!(w.1 >= smc::WINDOW_LEN && w.0.checked_add(w.1).is_some());
    }
    if let Ok(Some(w)) = smc::region(fdt) {
        assert!(w.1 != 0 && (w.0 | w.1) % smc::REGION_PAGE == 0);
        assert!(w.0.checked_add(w.1).is_some());
    }
    if let Ok(Some(w)) = wdt::find(fdt) {
        assert!(w.1 >= 0x20 && w.0.checked_add(w.1).is_some());
    }
    let _ = framebuffer::find(fdt);
    let _ = (fdt.stdout(), fdt.initrd(), fdt.acpi_rsdp(), fdt.tables());
    let _ = fdt.reservations().take(256).count();
    let _ = (fdt.resolve(b"serial0/bluetooth"), fdt.find_path(b"/chosen"));
    if let Ok(Some(seed)) = fdt.chosen_bytes(b"rng-seed") {
        assert!(inside(fdt.structure, seed));
    }
}

fuzz_target!(|data: &[u8]| {
    let Ok(fdt) = Fdt::from_bytes(data) else { return };
    blocks(&fdt, data);
    for n in fdt.nodes().take(256).flatten() {
        node(&fdt, &n);
    }
    finders(&fdt);
});
