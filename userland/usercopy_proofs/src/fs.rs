// NONOS Operating System (AGPL-3.0-or-later)
//! The volume a data read reaches: every read fills its buffer with 0x5A
//! and is counted, so a test sees whether a refused call read at all.

pub mod blockfs_volume {
    /// The first sector of the volume plan, as the kernel places it.
    pub const PLAN_LBA: u64 = 245_760;

    use std::cell::Cell;

    thread_local! {
        static READS: Cell<usize> = const { Cell::new(0) };
    }

    pub struct VolumeError;

    pub fn read_at(_name: &[u8], _offset: u64, out: &mut [u8]) -> Result<usize, VolumeError> {
        READS.with(|n| n.set(n.get() + 1));
        out.fill(0x5A);
        Ok(out.len())
    }

    /// The reads this thread made.
    pub fn reads() -> usize {
        READS.with(Cell::get)
    }
}
