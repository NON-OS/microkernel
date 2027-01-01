// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

//! The part of the block layer that says what a disk is, `identify.rs` and
//! what it asks, mounted as shipped but for the row: `disk` has only what
//! these files ask of one, and `kind` calls every drive an NVMe one. No disk
//! is kept here and the loader left no copy, so every question goes to the
//! disk named.

#[path = "../../../../../src/hardware/block_device/backend.rs"]
pub mod backend;
#[path = "../../../../../src/hardware/block_device/boot_rule.rs"]
pub(crate) mod boot_rule;
#[path = "../../../../../src/hardware/block_device/capacity.rs"]
pub mod capacity;
pub(crate) mod drive;
#[path = "../../../../../src/hardware/block_device/error.rs"]
pub mod error;
#[path = "../../../../../src/hardware/block_device/fit.rs"]
pub(crate) mod fit;
#[path = "../../../../../src/hardware/block_device/found.rs"]
pub(crate) mod found;
pub mod gpt;
#[path = "../../../../../src/hardware/block_device/identify.rs"]
pub(crate) mod identify;
#[path = "../../../../../src/hardware/block_device/read.rs"]
pub mod read;
#[path = "../../../../../src/hardware/block_device/seen.rs"]
pub(crate) mod seen;

pub use error::BlockDeviceError;

/// The questions of a row (`disk.rs`) that the mounted files ask.
pub(crate) mod disk {
    use super::BlockDeviceError;

    pub struct Disk {
        pub shown: fn(u32) -> &'static str,
        pub capacity: fn(u32) -> Result<u64, BlockDeviceError>,
        pub read: fn(u32, u64, &mut [u8]) -> Result<(), BlockDeviceError>,
        pub fits: fn(u32) -> bool,
        pub copy_answers: bool,
        pub by_table: fn() -> bool,
    }
}

pub(crate) mod kind {
    #[derive(Clone, Copy, PartialEq, Eq)]
    pub enum Kind {
        Nvme,
        UsbMsc,
    }

    impl super::backend::Backend {
        pub fn kind(&self) -> Kind {
            Kind::Nvme
        }
    }
}

pub(crate) mod kept {
    use super::{backend::Backend, verdict::Verdict, BlockDeviceError};

    pub(crate) fn chosen() -> Option<Backend> {
        None
    }

    pub(crate) fn verdict() -> Option<Verdict> {
        None
    }

    pub(crate) fn usable() -> Result<Option<Backend>, BlockDeviceError> {
        Ok(None)
    }
}

pub(crate) mod gone_said {
    pub(crate) fn note<T>(
        r: Result<T, super::BlockDeviceError>,
    ) -> Result<T, super::BlockDeviceError> {
        r
    }
}

pub(crate) mod mirror {
    pub(crate) fn read(_: u64, _: &mut [u8]) -> bool {
        false
    }

    pub(crate) fn capacity() -> Option<u64> {
        None
    }
}

pub(crate) mod select {
    use super::{backend::Backend, BlockDeviceError};

    pub(crate) fn selected() -> Result<Backend, BlockDeviceError> {
        Err(BlockDeviceError::Dead)
    }
}

/// Nothing is kept, so the disk answers every read.
pub(crate) mod verdict {
    pub(crate) struct Verdict;

    pub(crate) fn copy_first(_: Option<Verdict>, _: Option<bool>) -> bool {
        false
    }
}
