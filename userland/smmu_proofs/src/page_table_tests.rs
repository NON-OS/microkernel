// NONOS Operating System (AGPL-3.0-or-later)
//! Ranges the page tables refuse: each answer, and that a refused range
//! changed nothing and made no table.

use crate::bench::*;
use crate::driver_tests::{alone, attached, map, PA, PAGE, SID};
use crate::memory::addr::PhysAddr;
use crate::memory::iommu::{IommuDomain, IommuError, IommuProtection};

/// The last page under one level 3 table.
const LAST: u64 = 0x1f_f000;
/// The end of the 39 bits of address a domain has.
const END: u64 = 1 << 39;

fn map_as(domain: &IommuDomain, phys: u64, prot: IommuProtection) -> Result<(), IommuError> {
    // SAFETY: nobody reads through the addresses this unit answers with.
    unsafe { domain.map(0, PhysAddr::new(phys), PAGE, prot) }
}

#[test]
fn a_range_off_its_pages_or_past_the_end_is_refused() {
    alone(|| {
        let domain = attached();
        let before = frames_out();
        let bad = [(0x800, PAGE), (0, 0), (0, PAGE / 2), (END, PAGE), (END - 0x1000, 2 * PAGE)];
        for (iova, size) in bad {
            assert!(map(&domain, iova, size).is_err(), "map {iova:#x} {size:#x}");
            assert!(domain.unmap(iova, size).is_err(), "unmap {iova:#x} {size:#x}");
        }
        assert!(map_as(&domain, PA + 8, IommuProtection::READ_WRITE).is_err());
        let none = IommuProtection { read: false, write: false, ..IommuProtection::READ_WRITE };
        assert!(map_as(&domain, PA, none).is_err(), "nothing allowed is no mapping");
        assert_eq!((read(SID, 0), frames_out()), (None, before));
        map(&domain, END - 0x1000, PAGE).unwrap();
        assert_eq!(read(SID, END - 0x1000), Some(PA));
    });
}

#[test]
fn a_range_partly_mapped_is_refused_whole_and_makes_no_table() {
    alone(|| {
        let domain = attached();
        map(&domain, LAST + 0x1000, PAGE).unwrap();
        let before = frames_out();
        assert_eq!(map(&domain, LAST, 2 * PAGE), Err(IommuError::AlreadyMapped));
        assert_eq!(domain.unmap(LAST, 2 * PAGE), Err(IommuError::NotMapped));
        assert_eq!(domain.unmap(LAST + 0x1000, 2 * PAGE), Err(IommuError::NotMapped));
        assert_eq!((read(SID, LAST), read(SID, LAST + 0x1000)), (None, Some(PA)));
        assert_eq!(frames_out(), before);
    });
}
