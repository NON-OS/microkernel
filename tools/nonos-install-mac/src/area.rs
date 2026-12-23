// NONOS Operating System (AGPL-3.0-or-later)
//! The GPT partitions `partition` adds after the container of macOS, in
//! the order it adds them. The store, the plan and the data carry the types
//! the kernel finds them by (src/hardware/block_device/gpt/places.rs), one
//! partition each, so an Apple disk is read as every other NONOS disk is.

// Without the partition feature only uninstall and the tests reach it.
#![cfg_attr(not(feature = "partition"), allow(dead_code))]

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Area {
    /// Two kernel slots and their headers, which the stage reads.
    Boot,
    /// The package store.
    Store,
    /// The disk plan and the key header.
    Plan,
    Data,
}

pub const AREAS: [Area; 4] = [Area::Boot, Area::Store, Area::Plan, Area::Data];

/// The one partition an earlier build added for store, plan and data
/// together. Never added now, and still known, so uninstall removes it.
pub const OLD_DATA_TYPE: &str = "183E2CB4-0EF3-4FDC-81E1-328AE5BFE722";

impl Area {
    /// The GPT partition type.
    pub const fn kind(self) -> &'static str {
        match self {
            Area::Boot => "E50AD0D6-B66B-4852-8A35-3EA49017E627",
            Area::Store => "94FB361A-D500-4798-936B-06EB4685AA8F",
            Area::Plan => "6F5AE6D3-8FE5-4836-BA18-819E9FACC900",
            Area::Data => "2FB2309E-8C9C-4DE4-A941-0161EB222B66",
        }
    }

    /// The size in bytes: fixed, never the input of a person.
    pub const fn size(self) -> u64 {
        match self {
            // Two kernels of at most 512 MiB (the stage MAX_IMAGE), and
            // room for them to grow.
            Area::Boot => 4 << 30,
            // An x86_64 disk gives the store 120 MiB; no partition here can
            // grow later, so this one starts with room.
            Area::Store => 1 << 30,
            // As on an x86_64 disk.
            Area::Plan => 8 << 20,
            Area::Data => 128 << 30,
        }
    }

    /// The area a partition of type `content` is, if any.
    pub fn of(content: &str) -> Option<Area> {
        if content.eq_ignore_ascii_case(OLD_DATA_TYPE) {
            return Some(Area::Data);
        }
        AREAS.into_iter().find(|a| content.eq_ignore_ascii_case(a.kind()))
    }
}
