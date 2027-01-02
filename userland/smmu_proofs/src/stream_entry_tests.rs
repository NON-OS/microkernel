// NONOS Operating System (AGPL-3.0-or-later)
//! The streams of a domain: what the unit could fetch of an entry while it
//! is written, how many a domain holds, and the ends of the stream table.

use crate::bench::*;
use crate::driver_tests::{alone, map, PA, PAGE, SID};
use crate::memory::iommu::{DeviceAddress, IommuDomain, IommuError};
use crate::watch::{COMMANDS, STE_SEEN};

/// Streams one domain holds.
const MOST: u32 = 16;

#[test]
fn an_entry_translates_last_when_given_and_stops_first_when_taken() {
    alone(|| {
        let domain = IommuDomain::allocate().unwrap();
        domain.attach_device(DeviceAddress::stream(SID + 1)).unwrap();
        STE_SEEN.set(Some((SID, vec![])));
        domain.attach_device(DeviceAddress::stream(SID)).unwrap();
        let given = STE_SEEN.replace(Some((SID, vec![]))).unwrap().1;
        domain.detach_device(DeviceAddress::stream(SID)).unwrap();
        let taken = STE_SEEN.take().unwrap().1;
        let (live, attributes) = *given.last().unwrap();
        assert_eq!((live & 0b1111, attributes), (0b1011, 0xd4));
        assert_eq!(given[0], (1, attributes), "aborting while the rest is new");
        assert_eq!(taken[0], (1, attributes), "aborting while the rest is old");
        assert_eq!(taken.last(), Some(&(1, 0)));
    });
}

#[test]
fn a_new_table_of_streams_is_told_to_the_unit_before_its_first_entry() {
    alone(|| {
        let domain = IommuDomain::allocate().unwrap();
        COMMANDS.take();
        domain.attach_device(DeviceAddress::stream(SID)).unwrap();
        // CFGI_ALL, SYNC; CFGI_STE, CFGI_CD, SYNC.
        assert_eq!(COMMANDS.take(), [0x04, 0x46, 0x03, 0x05, 0x46]);
        domain.attach_device(DeviceAddress::stream(SID + 1)).unwrap();
        assert_eq!(COMMANDS.take(), [0x03, 0x05, 0x46], "the same table");
    });
}

#[test]
fn a_domain_holds_its_streams_up_to_the_most_and_loses_only_the_one_that_leaves() {
    alone(|| {
        let domain = IommuDomain::allocate().unwrap();
        map(&domain, 0, PAGE).unwrap();
        for sid in 0..MOST {
            domain.attach_device(DeviceAddress::stream(sid)).unwrap();
        }
        let one_more = domain.attach_device(DeviceAddress::stream(MOST));
        assert_eq!((one_more, read(MOST, 0)), (Err(IommuError::DeviceAttachFailed), None));
        for gone in 0..MOST {
            domain.detach_device(DeviceAddress::stream(gone)).unwrap();
            for sid in 0..MOST {
                assert_eq!(read(sid, 0), (sid > gone).then_some(PA), "{sid} without {gone}");
            }
        }
    });
}

#[test]
fn a_stream_past_the_table_is_no_stream_of_the_unit() {
    alone(|| {
        let domain = IommuDomain::allocate().unwrap();
        domain.attach_device(DeviceAddress::stream(0x7fff)).unwrap();
        let past = domain.attach_device(DeviceAddress::stream(0x8000));
        assert_eq!(past, Err(IommuError::NoIommu));
    });
}

#[test]
fn a_silent_unit_is_never_sent_more_than_its_queue_holds() {
    alone(|| {
        let domain = IommuDomain::allocate().unwrap();
        domain.attach_device(DeviceAddress::stream(SID)).unwrap();
        let (first, mut unmapped) = (get::<u32>(0x98), 0);
        ANSWERS.set(0);
        for page in 0..300u64 {
            map(&domain, page << 12, PAGE).unwrap();
            unmapped += u32::from(domain.unmap(page << 12, PAGE).is_ok());
        }
        // 256 commands on: the same index, the wrap bit turned.
        assert_eq!((unmapped, get::<u32>(0x98)), (0, first ^ 256));
        ANSWERS.set(usize::MAX);
        domain.detach_device(DeviceAddress::stream(SID)).unwrap();
        assert_eq!(descriptor(SID), None);
    });
}
