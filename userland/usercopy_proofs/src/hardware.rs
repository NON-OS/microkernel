// NONOS Operating System (AGPL-3.0-or-later)
//! The block devices a store read reaches: its errors as the kernel names
//! them, and a store and its copy in RAM that count their reads, fill what
//! they read with 0xA7, and can be told to refuse or to hold the sectors.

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
