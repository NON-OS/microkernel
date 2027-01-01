// NONOS Operating System (AGPL-3.0-or-later)
//! Domains of the driver over a unit that remembers what it translated:
//! what a device reaches after each step, and after one that failed.

use crate::bench::*;
use crate::memory::addr::PhysAddr;
use crate::memory::iommu::{DeviceAddress, IommuDomain, IommuError, IommuProtection};
use crate::smmu::{described_window, in_service_phandle};

pub const SID: u32 = 70;
pub const PAGE: usize = 4096;
/// The last page under one level 3 table: the next one needs another.
const LAST: u64 = 0x1f_f000;
pub const PA: u64 = 0x1_2345_6000;

/// One test on a unit in service: the driver holds one for the process.
pub fn alone(test: impl FnOnce() + Send) {
    unit_alone(|| {
        start();
        test();
    });
}

/// One test on a unit of its own, not yet up.
pub fn unit_alone(test: impl FnOnce() + Send) {
    static ONE: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    std::thread::scope(|s| s.spawn(test).join()).unwrap();
}

pub fn map(domain: &IommuDomain, iova: u64, size: usize) -> Result<(), IommuError> {
    // SAFETY: nobody reads through the addresses this unit answers with.
    unsafe { domain.map(iova, PhysAddr::new(PA), size, IommuProtection::READ_WRITE) }
}

pub fn attached() -> IommuDomain {
    let domain = IommuDomain::allocate().unwrap();
    domain.attach_device(DeviceAddress::stream(SID)).unwrap();
    domain
}

#[test]
fn a_device_reaches_what_is_mapped_and_nothing_once_it_is_not() {
    alone(|| {
        let domain = attached();
        map(&domain, LAST, 2 * PAGE).unwrap();
        assert_eq!((read(SID, LAST), read(SID, LAST + 0x1000)), (Some(PA), Some(PA + 0x1000)));
        assert_eq!((read(SID, 0), read(SID + 1, LAST)), (None, None));
        domain.unmap(LAST, 2 * PAGE).unwrap();
        assert_eq!((read(SID, LAST), read(SID, LAST + 0x1000)), (None, None));
        domain.detach_device(DeviceAddress::stream(SID)).unwrap();
        assert_eq!(descriptor(SID), None);
        assert_eq!(in_service_phandle(), Some(1));
        assert_eq!(described_window(), Some((0x905_0000, 0x2_0000)));
    });
}

#[test]
fn a_map_taken_back_partway_leaves_nothing_the_device_reaches() {
    alone(|| {
        let domain = attached();
        map(&domain, 0, PAGE).unwrap();
        LEFT.set(0);
        READS.set(Some((SID, LAST)));
        assert_eq!(map(&domain, LAST, 2 * PAGE), Err(IommuError::PageTableExhausted));
        assert_eq!((read(SID, LAST), read(SID, 0)), (None, Some(PA)));
    });
}

#[test]
fn a_map_taken_back_while_the_unit_is_silent_keeps_its_frames() {
    alone(|| {
        let domain = attached();
        map(&domain, 0, PAGE).unwrap();
        LEFT.set(0);
        ANSWERS.set(0);
        assert_eq!(map(&domain, LAST, 2 * PAGE), Err(IommuError::Stranded));
        assert_eq!(map(&domain, 0, PAGE), Err(IommuError::AlreadyMapped), "nothing was written");
    });
}

#[test]
fn whichever_command_an_attach_stops_at_the_stream_is_off_before_its_tables_go() {
    alone(|| {
        attached();
        let before = frames_out();
        for answers in 0.. {
            let domain = IommuDomain::allocate().unwrap();
            ANSWERS.set(answers);
            let attach = domain.attach_device(DeviceAddress::stream(SID));
            ANSWERS.set(usize::MAX);
            drop(domain);
            assert_eq!((descriptor(SID), frames_out()), (None, before), "{answers} commands");
            if attach.is_ok() {
                return assert_eq!(answers, 3);
            }
        }
    });
}

#[test]
fn whichever_allocation_fails_every_frame_of_the_domain_is_back() {
    alone(|| {
        attached();
        let before = frames_out();
        for left in 0.. {
            LEFT.set(left);
            let done = IommuDomain::allocate().and_then(|domain| {
                domain.attach_device(DeviceAddress::stream(SID))?;
                map(&domain, LAST, 2 * PAGE)
            });
            LEFT.set(usize::MAX);
            assert_eq!((descriptor(SID), frames_out()), (None, before), "{left} allocations");
            if done.is_ok() {
                // The level 1 table, the descriptor, one level 2, two level 3.
                return assert_eq!(left, 5);
            }
            assert_eq!(done, Err(IommuError::PageTableExhausted));
        }
    });
}
