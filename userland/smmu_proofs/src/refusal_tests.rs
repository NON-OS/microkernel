// NONOS Operating System (AGPL-3.0-or-later)
//! A bring-up that fails: what the unit then does to DMA.

use crate::bench::{describe_unit, descriptor, get, reg};
use crate::smmu::bring_up;

const IDR0: u64 = 0x00;
const CR0: u64 = 0x20;
const GBPA: u64 = 0x44;
const GERROR: u64 = 0x60;

#[test]
fn a_unit_refused_for_what_it_is_was_not_written_to() {
    crate::driver_tests::unit_alone(|| {
        describe_unit();
        // A linear stream table only (ST_LEVEL).
        reg(IDR0, get::<u32>(IDR0) & !(0b11 << 27));
        reg(CR0, 0x5a);
        assert!(bring_up().is_err());
        assert_eq!((get::<u32>(CR0), get::<u32>(GBPA)), (0x5a, 0));
    });
}

#[test]
fn a_unit_that_reports_an_error_once_on_is_left_with_every_stream_aborting() {
    crate::driver_tests::unit_alone(|| {
        describe_unit();
        reg(GERROR, 1);
        assert!(bring_up().is_err());
        // Translating through a table with no stream in it, and aborting
        // what comes while it is off (ABORT).
        assert_eq!(get::<u32>(CR0) & 1, 1);
        assert_eq!(get::<u32>(GBPA) & 1 << 20, 1 << 20);
        assert_eq!((0..256).find_map(descriptor), None);
    });
}
