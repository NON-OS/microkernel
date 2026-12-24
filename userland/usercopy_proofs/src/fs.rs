// NONOS Operating System (AGPL-3.0-or-later)
//! The volume a data read reaches: every read fills its buffer with 0x5A
//! and is counted, so a test sees whether a refused call read at all. The
//! person's objects are kept by length and byte sum alone, in eight slots a
//! thread, so a call that keeps one holds nothing on the heap.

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

    /// The largest object, as fs/blockfs_volume/user_obj ships it.
    pub const OBJECT_MAX: usize = 1 << 20;

    /// The byte every object read gives.
    pub const OBJECT_BYTE: u8 = 0xB4;

    const SLOTS: usize = 8;

    thread_local! {
        static OPEN: Cell<bool> = const { Cell::new(true) };
        static TOUCHES: Cell<usize> = const { Cell::new(0) };
        static OBJECTS: Cell<[Option<(u64, u64, u64)>; SLOTS]> =
            const { Cell::new([None; SLOTS]) };
    }

    fn touch() {
        TOUCHES.with(|n| n.set(n.get() + 1));
    }

    fn find(id: u64) -> Option<(u64, u64)> {
        OBJECTS.with(|o| o.get().iter().flatten().find(|s| s.0 == id).map(|s| (s.1, s.2)))
    }

    /// Open the volume of this thread, or close it.
    pub fn hold_open(on: bool) {
        OPEN.with(|o| o.set(on));
    }

    /// Take every object of this thread away.
    pub fn empty() {
        OBJECTS.with(|o| o.set([None; SLOTS]));
    }

    /// The object calls this thread made of the volume.
    pub fn touches() -> usize {
        TOUCHES.with(Cell::get)
    }

    /// The length and byte sum of object `id`, if there is one.
    pub fn object(id: u64) -> Option<(u64, u64)> {
        find(id)
    }

    pub fn open_machine_volume() -> Result<(), VolumeError> {
        if OPEN.with(Cell::get) {
            Ok(())
        } else {
            Err(VolumeError)
        }
    }

    pub fn user_put(id: u64, data: &[u8]) -> Result<(), VolumeError> {
        touch();
        let sum = data.iter().map(|&b| u64::from(b)).sum();
        let kept = (id, data.len() as u64, sum);
        OBJECTS.with(|o| {
            let mut all = o.get();
            let at = all
                .iter()
                .position(|s| s.is_some_and(|s| s.0 == id))
                .or_else(|| all.iter().position(Option::is_none))
                .ok_or(VolumeError)?;
            all[at] = Some(kept);
            o.set(all);
            Ok(())
        })
    }

    pub fn user_read(id: u64, offset: u64, out: &mut [u8]) -> Result<usize, VolumeError> {
        touch();
        let (len, _) = find(id).ok_or(VolumeError)?;
        let n = len.saturating_sub(offset).min(out.len() as u64) as usize;
        out[..n].fill(OBJECT_BYTE);
        Ok(n)
    }

    pub fn user_size(id: u64) -> Result<u64, VolumeError> {
        touch();
        find(id).map(|s| s.0).ok_or(VolumeError)
    }

    pub fn user_remove(id: u64) -> Result<(), VolumeError> {
        touch();
        OBJECTS.with(|o| {
            let mut all = o.get();
            let at = all.iter().position(|s| s.is_some_and(|s| s.0 == id)).ok_or(VolumeError)?;
            all[at] = None;
            o.set(all);
            Ok(())
        })
    }
}
