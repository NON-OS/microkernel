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

//! The BAR layout check: the layout passes of a Navi 21, and each way a BAR
//! can be wrong is refused with the index it was found at.

use nonos_amdgpu::regs::*;

fn bar(base: u64, size: u64, is_64: bool) -> Option<Bar> {
    Some(Bar { base, size, memory: true, is_64 })
}

/// What a Navi 21 reports with resizable BAR on: 16 GiB VRAM, 2 MiB
/// doorbells, 1 MiB registers, a 256-byte I/O BAR.
fn navi21() -> [Option<Bar>; 6] {
    let io = Some(Bar { base: 0xe000, size: 0x100, memory: false, is_64: false });
    [bar(0x40_0000_0000, 16 << 30, true), None, bar(0x44_0000_0000, 2 << 20, true), None, io, bar(0xfcd0_0000, 1 << 20, false)]
}

#[test]
fn a_navi21_layout_passes() {
    let l = layout(&navi21()).expect("navi21 layout");
    assert_eq!(l.vram.size, 16 << 30);
    assert_eq!(l.doorbell.size, 2 << 20);
    assert_eq!(l.mmio.base, 0xfcd0_0000);
}

#[test]
fn each_missing_bar_is_named() {
    for index in [VRAM_BAR, DOORBELL_BAR, MMIO_BAR] {
        let mut b = navi21();
        b[index] = None;
        assert_eq!(layout(&b), Err(BarRefusal::Missing { index }));
    }
}

#[test]
fn an_io_bar_where_memory_belongs_is_refused() {
    for index in [VRAM_BAR, DOORBELL_BAR, MMIO_BAR] {
        let mut b = navi21();
        b[index] = b[index].map(|x| Bar { memory: false, ..x });
        assert_eq!(layout(&b), Err(BarRefusal::NotMemory { index }));
    }
}

#[test]
fn vram_and_doorbells_must_be_64_bit() {
    for index in [VRAM_BAR, DOORBELL_BAR] {
        let mut b = navi21();
        b[index] = b[index].map(|x| Bar { is_64: false, ..x });
        assert_eq!(layout(&b), Err(BarRefusal::Not64Bit { index }));
    }
}

#[test]
fn every_size_and_base_alignment_is_checked() {
    for shift in 0..40u32 {
        for size in [1u64 << shift, (1u64 << shift) + 1, 0] {
            for base in [0xfcd0_0000u64, 0xfcd0_0000 + 4, 0] {
                let mut b = navi21();
                b[MMIO_BAR] = bar(base, size, false);
                let well_formed = size.is_power_of_two() && base % size == 0;
                let got = layout(&b);
                match (well_formed, size >= MMIO_NEED) {
                    (false, _) => assert_eq!(got, Err(BarRefusal::Malformed { index: MMIO_BAR })),
                    (true, false) => assert_eq!(got, Err(BarRefusal::MmioTooSmall { need: MMIO_NEED, have: size })),
                    (true, true) => assert!(got.is_ok(), "{size:#x} at {base:#x}"),
                }
            }
        }
    }
}

#[test]
fn the_register_bar_covers_every_pre_discovery_register() {
    for r in [MM_INDEX, MM_DATA, MM_INDEX_HI, RCC_CONFIG_MEMSIZE, MP0_SMN_C2PMSG_33] {
        assert!(r.byte() + 4 <= MMIO_NEED, "{r:?}");
    }
    assert_eq!(MMIO_NEED, 0x5_8188);
    const { assert!(MMIO_NEED <= 512 << 10, "a 512 KiB register BAR holds them") };
}
