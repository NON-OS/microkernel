// NONOS Operating System (AGPL-3.0-or-later)
//! One DART address space against model memory: a page maps, translates
//! and unmaps; nothing is mapped twice or replaced in place; addresses off
//! a page, past the tables' reach or past what an entry holds are refused
//! with nothing written; and a mapping that runs out of memory part way
//! leaves every earlier mapping as it was.

use std::collections::HashMap;

use crate::dart::geometry::{from_params, Geometry, ENTRIES, PAGE};
use crate::dart::pte::{Access, PA_LIMIT};
use crate::dart::table::{MapError, Space, Tables};

/// Tables at 0x10_0000_0000 upward; at most `left` more of them.
pub struct Model {
    pub tables: HashMap<u64, Vec<u64>>,
    pub left: usize,
}

impl Tables for Model {
    fn alloc(&mut self) -> Option<u64> {
        self.left = self.left.checked_sub(1)?;
        let pa = 0x10_0000_0000 + self.tables.len() as u64 * PAGE;
        self.tables.insert(pa, vec![0; ENTRIES]);
        Some(pa)
    }

    fn read(&self, table: u64, index: usize) -> u64 {
        self.tables[&table][index]
    }

    fn write(&mut self, table: u64, index: usize, entry: u64) {
        self.tables.get_mut(&table).expect("a write into no table")[index] = entry;
    }

    /// A freed table stays in the map, empty, so a later read of it panics
    /// and the next table still gets a fresh address.
    fn free(&mut self, table: u64) {
        assert!(!self.tables[&table].is_empty(), "a table freed twice");
        self.tables.insert(table, Vec::new());
    }
}

pub fn geometry(ias: u32) -> Geometry {
    from_params((42 << 24) | (ias << 16), 16).unwrap()
}

const RW: Access = Access { read: true, write: true, cached: true };

#[test]
fn a_page_maps_translates_and_unmaps() {
    for ias in [36, 42] {
        let mut m = Model { tables: HashMap::new(), left: 16 };
        let s = Space::new(geometry(ias), &mut m).unwrap();
        let iova = (1 << (ias - 1)) + 3 * PAGE;
        assert_eq!(s.map(&mut m, iova, 0x8_0000_4000, RW), Ok(()));
        assert_eq!(m.tables.len() as u32, s.geometry.levels, "one table a level");
        assert_eq!(s.translate(&mut m, iova + 0x123), Some((0x8_0000_4123, RW)));
        assert_eq!(s.translate(&mut m, iova + PAGE), None);
        assert_eq!(s.map(&mut m, iova, 0x8_0000_8000, RW), Err(MapError::Mapped));
        let stale = s.unmap(&mut m, iova).expect("mapped");
        assert_eq!(stale.iova, iova);
        assert_eq!(s.translate(&mut m, iova), None);
        assert!(s.unmap(&mut m, iova).is_none());
    }
}

#[test]
fn asking_about_an_address_never_mapped_makes_no_table() {
    for ias in [36, 42] {
        let mut m = Model { tables: HashMap::new(), left: 16 };
        let s = Space::new(geometry(ias), &mut m).unwrap();
        assert!(s.unmap(&mut m, PAGE).is_none());
        assert_eq!(s.translate(&mut m, PAGE), None);
        assert_eq!(m.tables.len(), 1, "the root alone");
    }
}

#[test]
fn what_no_entry_can_say_is_refused_with_nothing_written() {
    let mut m = Model { tables: HashMap::new(), left: 16 };
    let s = Space::new(geometry(36), &mut m).unwrap();
    let none = Access { read: false, write: false, cached: true };
    let cases = [
        (PAGE + 1, PAGE, RW, MapError::Unaligned),
        (PAGE, PAGE + 0x1000, RW, MapError::Unaligned),
        (1 << 36, PAGE, RW, MapError::OutOfRange),
        (PAGE, PA_LIMIT, RW, MapError::Unmappable),
        (PAGE, PAGE, none, MapError::Unmappable),
    ];
    for (iova, pa, a, why) in cases {
        assert_eq!(s.map(&mut m, iova, pa, a), Err(why), "{iova:#x} {pa:#x}");
    }
    assert_eq!(m.tables.len(), 1, "no table made for a refused mapping");
    assert!(m.tables.values().all(|t| t.iter().all(|&e| e == 0)));
    assert_eq!(s.translate(&mut m, 1 << 36), None, "past the reach is never aliased");
}

#[test]
fn running_out_of_tables_part_way_keeps_what_was_mapped() {
    let mut m = Model { tables: HashMap::new(), left: 2 };
    let s = Space::new(geometry(42), &mut m).unwrap();
    assert_eq!(s.map(&mut m, 0, PAGE, RW), Err(MapError::NoMemory));
    let mut m = Model { tables: HashMap::new(), left: 3 };
    let s = Space::new(geometry(42), &mut m).unwrap();
    assert_eq!(s.map(&mut m, 0, PAGE, RW), Ok(()));
    assert_eq!(s.map(&mut m, 1 << 41, 2 * PAGE, RW), Err(MapError::NoMemory));
    assert_eq!(s.translate(&mut m, 0), Some((PAGE, RW)));
    assert_eq!(s.translate(&mut m, 1 << 41), None);
}
