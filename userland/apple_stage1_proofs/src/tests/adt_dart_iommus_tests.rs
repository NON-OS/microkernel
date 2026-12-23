// NONOS Operating System (AGPL-3.0-or-later)
//! A device `iommus`, resolved from its ADT `iommu-parent` and read back
//! by the kernel: the phandle names the DART the stage wrote for the
//! the DART of mapper, the cell is the stream of the mapper; a parent no kept mapper
//! has, one on a DART left out, or any parent once the DARTs were refused,
//! yields no `iommus` at all.

use super::adt_dart_tests::{adt_with, dart, mapper, two};
use crate::adt::Adt;
use crate::adt_dart::{find, DartError, PHANDLE_BASE};
use crate::arch::fdt::find::dart as kernel_dart;
use crate::arch::fdt::find::iommus::{iommus as kernel_iommus, Iommus};
use crate::arch::fdt::parser::Fdt;
use crate::fdt_write::FdtWriter;
use crate::kernel_tree_dart::{iommus, write, write_iommus};

#[test]
fn a_parent_resolves_to_the_kernel_phandle_of_its_dart_and_its_stream() {
    let d = Ok(find(&Adt::new(&adt_with(two())).unwrap()).unwrap());
    assert_eq!(iommus(&d, 0x50), Some([PHANDLE_BASE, 1]));
    assert_eq!(iommus(&d, 0x52), Some([PHANDLE_BASE + 1, 5]));
    assert_eq!(iommus(&d, 0x53), None);
    assert_eq!(iommus(&Err(DartError::Mapper), 0x50), None);
    let wide = adt_with(vec![dart("dart-acio0", 0x0_8000_0000, 2, vec![mapper("m", 0x60, 2)])]);
    assert_eq!(iommus(&Ok(find(&Adt::new(&wide).unwrap()).unwrap()), 0x60), None);
}

#[test]
fn the_kernel_reads_a_written_iommus_as_that_dart_and_stream() {
    let d = Ok(find(&Adt::new(&adt_with(two())).unwrap()).unwrap());
    let (mut out, mut strings) = (vec![0u8; 8192], vec![0u8; 512]);
    let mut w = FdtWriter::new(&mut out, &mut strings).unwrap();
    w.begin_node("").unwrap();
    w.prop_u32("#address-cells", 2).unwrap();
    w.prop_u32("#size-cells", 2).unwrap();
    write(&mut w, d.as_ref().unwrap()).unwrap();
    w.begin_node("hid").unwrap();
    assert_eq!(write_iommus(&mut w, &d, 0x52), Ok(Some(())));
    assert_eq!(write_iommus(&mut w, &d, 0x99), Ok(None), "nothing written for it");
    w.end_node().unwrap();
    w.end_node().unwrap();
    let len = w.finish().unwrap();
    let fdt = Fdt::from_bytes(&out[..len]).unwrap();
    let hid = fdt.find_path(b"/hid").unwrap().unwrap();
    let Iommus::Streams { entries, count } = kernel_iommus(&fdt, &hid).unwrap() else {
        panic!("no streams read back");
    };
    assert_eq!((entries[0], count), ((PHANDLE_BASE + 1, 5), 1));
    let darts = kernel_dart::find(&fdt).unwrap();
    assert_eq!(darts.by_phandle(entries[0].0).map(|i| i.base), Some(0x2_8480_0000));
}
