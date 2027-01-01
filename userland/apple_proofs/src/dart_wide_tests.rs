// NONOS Operating System (AGPL-3.0-or-later)
//! Device addresses past 40 bits, as the `vm-base` of a DART of the M5 gives
//! them: reached through three levels of tables where PARAMS3 says at least
//! 41 bits, and refused where it says fewer.

use std::collections::HashMap;

use crate::dart::geometry::PAGE;
use crate::dart::regs::*;
use crate::dart::set::{DartSet, SetError, Unit};
use crate::dart::table::MapError;
use crate::dart_table_tests::Model;
use crate::dart_unit_model::{Regs, P3_36, RW};

const PA: u64 = 0x9_0000_0000;

#[test]
fn a_device_address_of_forty_one_bits_is_reached_by_a_dart_that_wide() {
    const VM_BASE: u64 = 0x100_0000_4000;
    for ias in [40, 41, 42] {
        let (r, mut t) =
            (Regs::new((42 << 24) | (ias << 16), 8), Model { tables: HashMap::new(), left: 8 });
        let mut s = DartSet::new(vec![Unit::probe(0x100, &r).unwrap()]);
        let d = s.allocate().unwrap();
        s.attach(d, 0x100, 0, &mut t).unwrap();
        let space = s.space(d).unwrap();
        assert_eq!(space.geometry.levels, 3);
        assert_eq!(r.get(tcr(0)), TCR_TRANSLATE_ENABLE | TCR_FOUR_LEVEL);
        let mapped = s.map(d, (VM_BASE, PA, 2 * PAGE), RW, &mut t);
        if ias < 41 {
            assert_eq!(mapped, Err(SetError::Map(MapError::OutOfRange)));
            continue;
        }
        assert_eq!(mapped, Ok(()));
        assert_eq!(space.translate(&mut t, VM_BASE + PAGE + 8), Some((PA + PAGE + 8, RW)));
        assert_eq!(space.translate(&mut t, VM_BASE & 0xff_ffff_ffff), None, "no alias below");
        s.unmap(d, VM_BASE, 2 * PAGE, &mut t).unwrap();
        assert_eq!(space.translate(&mut t, VM_BASE), None);
    }
}

#[test]
fn a_narrow_dart_beside_it_takes_no_bit_from_a_wide_one() {
    const VM_BASE: u64 = 0x100_0000_4000;
    let (wide, narrow) = (Regs::new((42 << 24) | (41 << 16), 8), Regs::new(P3_36, 8));
    for units in [[(0x100, &wide), (0x101, &narrow)], [(0x101, &narrow), (0x100, &wide)]] {
        let mut t = Model { tables: HashMap::new(), left: 8 };
        let mut s = DartSet::new(units.map(|(p, r)| Unit::probe(p, r).unwrap()).into());
        assert_eq!((s.width(0x100), s.width(0x101), s.width(0x102)), (Some(41), Some(36), None));
        assert_eq!(s.ias(), Some(36));
        let d = s.allocate().unwrap();
        s.attach(d, 0x100, 0, &mut t).unwrap();
        assert_eq!(s.map(d, (VM_BASE, PA, PAGE), RW, &mut t), Ok(()));
    }
}
