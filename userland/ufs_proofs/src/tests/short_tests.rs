// NONOS Operating System (AGPL-3.0-or-later)
//! A device that answers GOOD and says it moved only part of a transfer:
//! underflow or overflow in the Response UPIU flags, with a residual count
//! (JESD220, as recalled, unverified). A READ or WRITE that short fails, so
//! the bytes it left are never served as read or answered as kept; an
//! INQUIRY may answer less than it was allowed.

use crate::model::{Cfg, Rig};
use crate::ufs::disk::rw::{read, write};
use crate::ufs::error::{wire_status, UfsError};
use crate::ufs::scsi::codes::{INQUIRY, READ_10, WRITE_10};
use crate::ufs::slot::layout::RSP_READ;
use crate::ufs::upiu::response::Rsp;

#[test]
fn a_read_the_device_says_it_left_unfilled_fails() {
    let rig = Rig::new(Cfg::default());
    let ufs = rig.up(false).unwrap();
    let u = *ufs.unit(0).unwrap();
    write(&rig.m, &ufs, &u, 3, 1, &[0x5A; 4096]).unwrap();
    rig.m.short.set(Some(READ_10));
    let mut back = vec![0xAAu8; 4096];
    assert_eq!(read(&rig.m, &ufs, &u, 3, 1, &mut back), Err(UfsError::Short(4096)));
    assert_eq!(wire_status(UfsError::Short(4096)), -5, "the reader is told EIO");
    rig.m.short.set(None);
    read(&rig.m, &ufs, &u, 3, 1, &mut back).unwrap();
    assert!(back.iter().all(|&b| b == 0x5A), "the next read is served whole");
}

#[test]
fn a_write_the_device_says_it_took_only_in_part_is_not_answered_as_kept() {
    let rig = Rig::new(Cfg::default());
    let ufs = rig.up(false).unwrap();
    let u = *ufs.unit(0).unwrap();
    rig.m.short.set(Some(WRITE_10));
    assert_eq!(write(&rig.m, &ufs, &u, 3, 1, &[0x77; 4096]), Err(UfsError::Short(4096)));
}

#[test]
fn an_inquiry_that_answers_less_than_it_was_allowed_still_brings_the_unit_up() {
    let rig = Rig::new(Cfg::default());
    rig.m.short.set(Some(INQUIRY));
    assert!(rig.up(false).is_ok());
}

fn rsp(flags: u8, residual: u32) -> u32 {
    let mut r = [0u8; RSP_READ];
    r[1] = flags;
    r[12..16].copy_from_slice(&residual.to_be_bytes());
    Rsp(&r).residual()
}

#[test]
fn the_residual_counts_only_under_a_flag_and_a_flag_alone_is_short() {
    assert_eq!(rsp(0, 512), 0, "a count with no flag is not read");
    assert_eq!(rsp(0x20, 512), 512, "underflow");
    assert_eq!(rsp(0x40, 7), 7, "overflow");
    assert_eq!(rsp(0x20, 0), 1, "a flag with no count is still short");
    assert_eq!(rsp(0x9F, 512), 0, "other flag bits are not the residual");
}
