// NONOS Operating System (AGPL-3.0-or-later)
//! What a domain leaves behind: nothing for the next one, its frames for
//! nobody while the unit does not confirm, and its streams to itself.

use crate::bench::*;
use crate::driver_tests::{alone, attached, map, PA, PAGE, SID};
use crate::memory::iommu::{DeviceAddress, IommuDomain, IommuError};

#[test]
fn the_next_domain_sees_no_translation_of_the_last() {
    alone(|| {
        let domain = attached();
        map(&domain, 0, PAGE).unwrap();
        assert_eq!(read(SID, 0), Some(PA));
        let id = domain.id();
        drop(domain);
        let next = attached();
        assert_eq!((next.id(), read(SID, 0)), (id, None));
    });
}

#[test]
fn a_domain_the_unit_does_not_let_go_keeps_its_frames_and_its_id() {
    alone(|| {
        let domain = attached();
        let (id, held) = (domain.id(), frames_out());
        ANSWERS.set(0);
        drop(domain);
        ANSWERS.set(usize::MAX);
        assert_eq!(frames_out(), held);
        assert_ne!(IommuDomain::allocate().unwrap().id(), id);
    });
}

#[test]
fn a_stream_is_in_one_domain_until_it_leaves_it() {
    alone(|| {
        let (first, second) = (attached(), IommuDomain::allocate().unwrap());
        let stream = DeviceAddress::stream(SID);
        let own = descriptor(SID);
        assert_eq!(second.attach_device(stream), Err(IommuError::DeviceAttachFailed));
        second.detach_device(stream).unwrap();
        assert_eq!(descriptor(SID), own, "not the stream of the second");
        first.attach_device(stream).unwrap();
        assert_eq!(descriptor(SID), own);
        first.detach_device(stream).unwrap();
        second.attach_device(stream).unwrap();
        assert!(descriptor(SID).is_some() && descriptor(SID) != own);
    });
}

#[test]
fn a_stream_with_no_memory_for_its_entry_leaves_the_domain_free_to_end() {
    alone(|| {
        let before = frames_out();
        let domain = IommuDomain::allocate().unwrap();
        LEFT.set(0);
        let attach = domain.attach_device(DeviceAddress::stream(SID));
        assert_eq!(attach, Err(IommuError::PageTableExhausted));
        drop(domain);
        assert_eq!(frames_out(), before);
    });
}
