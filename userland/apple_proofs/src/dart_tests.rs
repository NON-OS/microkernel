// NONOS Operating System (AGPL-3.0-or-later)
//! The t8110 DART geometry and entries: PARAMS3 and PARAMS4 read as
//! Linux reads them, refused where the tables cannot serve them; the level
//! count and the indices cover every device address once; and every entry
//! reads back as the page or table it was made for, with the sub-page
//! window open and the access bits as asked.

use crate::dart::geometry::*;
use crate::dart::pte::{self, Access};
use crate::dart::regs;

const fn params3(oas: u32, ias: u32) -> u32 {
    (oas << 24) | (ias << 16)
}

#[test]
fn params_give_the_tables_linux_would_build() {
    let g = from_params(params3(42, 36), 16).unwrap();
    assert_eq!((g.ias, g.oas, g.streams, g.levels, g.four_level()), (36, 42, 16, 2, false));
    let g = from_params(params3(42, 42), 256).unwrap();
    assert_eq!((g.levels, g.four_level()), (3, true));
    let g = from_params(params3(36, 32), 1).unwrap();
    assert_eq!(g.levels, 2, "never fewer than two");
    assert_eq!(from_params(params3(40, 36), 4), Err(Refused::OutputWidth(40)));
    assert_eq!(from_params(params3(36, 42), 4), Err(Refused::InputWidth(42)));
    assert_eq!(from_params(params3(36, 14), 4), Err(Refused::InputWidth(14)));
    assert_eq!(from_params(params3(42, 36), 0), Err(Refused::Streams(0)));
    assert_eq!(from_params(params3(42, 36), 257), Err(Refused::Streams(257)));
}

#[test]
fn the_indices_of_every_level_rebuild_the_page_address() {
    for ias in [32, 36, 40, 42] {
        let g = from_params(params3(42, ias), 1).unwrap();
        assert!(PAGE_SHIFT + LEVEL_BITS * g.levels >= ias, "the levels reach {ias} bits");
        let inside = [0, PAGE, (0x1234_5678 << 4) & (g.iova_end() - 1), g.iova_end() - PAGE];
        for iova in inside {
            let mut back = 0u64;
            for l in 0..g.levels {
                back = (back << LEVEL_BITS) | g.index(iova, l) as u64;
            }
            assert_eq!(back << PAGE_SHIFT, iova & !(PAGE - 1));
        }
    }
}

#[test]
fn a_page_entry_holds_its_address_and_access() {
    let rw = Access { read: true, write: true, cached: true };
    let e = pte::page(0x8_0000_4000, rw).unwrap();
    assert_eq!(e, 1 | ((0x8_0000_4000u64 >> 4) & 0x3f_ffff_fc00) | (0xfff << 40));
    assert_eq!((pte::target(e), pte::access(e)), (0x8_0000_4000, rw));
    let ro = Access { read: true, write: false, cached: false };
    let e = pte::page(pte::PA_LIMIT - PAGE, ro).unwrap();
    assert_eq!((pte::target(e), pte::access(e), e & 0b1110), (pte::PA_LIMIT - PAGE, ro, 0b0110));
    let none = Access { read: false, write: false, cached: true };
    assert_eq!(pte::page(0x4000, none), None, "neither read nor write is no mapping");
    assert_eq!(pte::page(0x4001, rw), None);
    assert_eq!(pte::page(0x2000, rw), None, "4 KiB is not a DART page");
    assert_eq!(pte::page(pte::PA_LIMIT, rw), None);
    let t = pte::table(0x1_0000_c000).unwrap();
    assert_eq!((pte::valid(t), pte::target(t), t >> 40), (true, 0x1_0000_c000, 0));
}

#[test]
fn every_register_the_driver_can_name_lies_aligned_inside_the_window() {
    let fixed = [regs::PARAMS3, regs::PARAMS4, regs::TLB_CMD, regs::ERROR, regs::ERROR_MASK];
    let fixed = fixed.into_iter().chain([regs::ERROR_ADDR_LO, regs::ERROR_ADDR_HI, regs::PROTECT]);
    let streams = (0..=255u8).flat_map(|s| [regs::tcr(s), regs::ttbr(s)]);
    let words = (0..=u32::MAX).step_by(0x0101_0101).map(regs::enable_word);
    for r in fixed.chain(streams).chain(words) {
        assert!(r.offset() % 4 == 0 && r.offset() + 4 <= regs::WINDOW_LEN, "{r:?}");
    }
    assert_eq!((regs::tcr(0).offset(), regs::tcr(255).offset()), (0x1000, 0x13fc));
    assert_eq!((regs::ttbr(0).offset(), regs::ttbr(255).offset()), (0x1400, 0x17fc));
    assert_eq!(regs::stream_of(regs::ttbr(9)), Some((false, 9)));
    assert_eq!(regs::stream_of(regs::ERROR), None);
    assert_eq!(regs::WINDOW_LEN, 0x1800);
    assert_eq!(regs::tlb_flush(7), (1 << 8) | 7);
    assert_eq!(regs::error(0x8050_0123), Some((5, 0x123)));
    assert_eq!(regs::error(0x0050_0123), None);
}
