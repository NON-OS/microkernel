// NONOS Operating System (AGPL-3.0-or-later)
//! The SART against its registers as Linux describes them, by plain numbers:
//! each layout's entry, a name without a layout refused before anything is
//! read, a range allowed only when aligned, whole, short enough and clear of
//! every other, and taken back by the same range.

use crate::apple::aic::Regs;
use crate::apple::sart::{Sart, SartError};
use crate::sart_model::Model;

const V: [&[u8]; 3] = [b"apple,t8015-sart", b"apple,t8103-sart", b"apple,t6000-sart"];
const PA: u64 = 0x8_1234_5000;

#[test]
fn each_layout_writes_its_own_entry_live_last_and_dead_first() {
    let want: [&[(u32, u32)]; 3] = [
        &[(0x40, 0x81_2345), (0x00, 0x0f00_0003)],
        &[(0x40, 0x81_2345), (0x00, 0xff00_0003)],
        &[(0x40, 0x81_2345), (0x80, 3), (0x00, 0xff)],
    ];
    for (name, want) in V.into_iter().zip(want) {
        let m = Model::new();
        let mut s = Sart::probe(&m, name).unwrap();
        s.allow(PA, 0x3000).unwrap();
        assert_eq!(*m.writes.borrow(), want);
        m.writes.borrow_mut().clear();
        assert_eq!(s.remove(PA, 0x2000), Err(SartError::NotOurs), "only the same range");
        s.remove(PA, 0x3000).unwrap();
        assert_eq!(m.writes.borrow()[0], (0, 0), "dead before its address changes");
        assert_eq!(*m.regs.borrow(), [0; 48]);
        assert_eq!(s.remove(PA, 0x3000), Err(SartError::NotOurs));
    }
}

#[test]
fn the_m5_sart_is_refused_by_name_with_no_register_touched() {
    struct Never;
    impl Regs for Never {
        fn read(&self, _: u32) -> u32 {
            panic!("read")
        }
        fn write(&self, _: u32, _: u32) {
            panic!("written")
        }
    }
    assert_eq!(Sart::probe(Never, b"sart,coastguard").err(), Some(SartError::Coastguard));
    for other in [&b"apple,t8142-sart"[..], b"sart", b"", b"apple,t8103-sart\0"] {
        assert_eq!(Sart::probe(Never, other).err(), Some(SartError::Unknown));
    }
}

#[test]
fn a_range_is_refused_unaligned_empty_past_the_end_or_too_long() {
    for (name, most) in V.into_iter().zip([0x7_ffffu64, 0xff_ffff, 0x3fff_ffff]) {
        let m = Model::new();
        let mut s = Sart::probe(&m, name).unwrap();
        for (pa, len, e) in [
            (PA, 0, SartError::Empty),
            (PA + 1, 0x1000, SartError::Unaligned),
            (PA, 0x1001, SartError::Unaligned),
            (!0xfff, 0x1000, SartError::Overflow),
            (1 << 44, 0x1000, SartError::Overflow),
            (PA, (most + 1) << 12, SartError::TooLong),
            (PA, 1 << 45, SartError::Overflow),
            ((1 << 44) - 0x1000, 0x2000, SartError::Overflow),
        ] {
            assert_eq!(s.allow(pa, len), Err(e), "{pa:#x} {len:#x}");
        }
        assert!(m.writes.borrow().is_empty());
        s.allow(PA, most << 12).unwrap();
        s.allow((1 << 44) - 0x1000, 0x1000).unwrap();
    }
}

#[test]
fn an_overlap_with_any_live_entry_is_refused_and_a_neighbour_is_not() {
    let m = Model::new();
    m.set(4, 0xff);
    m.set(0x44, 0x100);
    m.set(0x84, 4);
    let mut s = Sart::probe(&m, V[2]).unwrap();
    assert_eq!(s.firmware(), 0b10);
    s.allow(0x20_0000, 0x4000).unwrap();
    for (base, slot) in [(0x10_0000, 1), (0x20_0000, 0)] {
        for (pa, len) in [(0, 0x4000), (0x3000, 0x1000), (0x1000, 0x1000)] {
            assert_eq!(s.allow(base + pa, len), Err(SartError::Overlap(slot)));
        }
        assert_eq!(s.allow(base - 0x1000, 0x2000), Err(SartError::Overlap(slot)));
        assert_eq!(s.allow(base - 0x1000, 0x8000), Err(SartError::Overlap(slot)));
        s.allow(base - 0x1000, 0x1000).unwrap();
        s.allow(base + 0x4000, 0x1000).unwrap();
    }
}
