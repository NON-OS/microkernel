// NONOS Operating System (AGPL-3.0-or-later)
//! The block devices a store or drive read reaches: its errors as the
//! kernel names them, a store and its copy in RAM that count their reads,
//! fill what they read with 0xA7, and can be told to refuse or to hold the
//! sectors, and the data drives by role, whose reads are the store's.

#[path = "../../../src/hardware/block_device"]
pub mod block_device {
    mod error;

    pub use error::BlockDeviceError;
    use std::cell::Cell;

    thread_local! {
        static READS: Cell<usize> = const { Cell::new(0) };
        static REFUSE: Cell<Option<BlockDeviceError>> = const { Cell::new(None) };
        static COPY_HOLDS: Cell<bool> = const { Cell::new(false) };
    }

    pub fn read_store(_lba: u64, out: &mut [u8]) -> Result<(), BlockDeviceError> {
        READS.with(|n| n.set(n.get() + 1));
        if let Some(e) = REFUSE.with(Cell::get) {
            return Err(e);
        }
        out.fill(0xA7);
        Ok(())
    }

    /// The data drives, kept by role as the kernel keeps them, with
    /// their rule as it ships.
    pub mod data_drive {
        pub mod rule;

        use super::BlockDeviceError;
        use rule::{bound, role_of, Drives, Offer, Shape};
        use std::cell::RefCell;

        thread_local! {
            static DRIVES: RefCell<Drives<u8>> = const { RefCell::new(Drives::new()) };
        }

        pub enum DriveError {
            NoDrive,
            Shape(Shape),
            Disk(BlockDeviceError),
        }

        /// A disk `disk` of `sectors` sectors whose first sector is
        /// `sector0`, offered as a data drive: whether it is the drive of
        /// its role now, or None when it names no role.
        pub fn plug(sector0: &[u8], disk: u8, sectors: u64) -> Option<bool> {
            let role = role_of(sector0)?;
            let offer = DRIVES.with(|d| d.borrow_mut().offer(role, disk, sectors, None));
            Some(matches!(offer, Offer::Kept | Offer::Again))
        }

        /// The drive of `role` gone.
        pub fn unplug(role: u8) {
            DRIVES.with(|d| d.borrow_mut().forget(role));
        }

        pub fn read_drive(role: u8, lba: u64, out: &mut [u8]) -> Result<(), DriveError> {
            let (_, sectors) = DRIVES.with(|d| d.borrow().get(role)).ok_or(DriveError::NoDrive)?;
            bound(lba, out.len() as u64, sectors).map_err(DriveError::Shape)?;
            super::read_store(lba, out).map_err(DriveError::Disk)
        }
    }

    pub mod store_copy {
        pub fn read(_lba: u64, out: &mut [u8]) -> bool {
            if !super::COPY_HOLDS.with(std::cell::Cell::get) {
                return false;
            }
            super::READS.with(|n| n.set(n.get() + 1));
            out.fill(0xC5);
            true
        }
    }

    /// The device reads this thread made, the store's and the copy's.
    pub fn reads() -> usize {
        READS.with(Cell::get)
    }

    /// Have the store refuse every read with `e`, or answer again.
    pub fn refuse(e: Option<BlockDeviceError>) {
        REFUSE.with(|r| r.set(e));
    }

    /// Have the copy in RAM hold every sector, or none.
    pub fn copy_holds(on: bool) {
        COPY_HOLDS.with(|c| c.set(on));
    }
}
