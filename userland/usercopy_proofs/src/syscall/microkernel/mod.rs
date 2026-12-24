// NONOS Operating System (AGPL-3.0-or-later)
//! The microkernel calls whose buffers are taken fallibly, as they ship:
//! the payload of an IPC send, the bounce of a data read, MkStoreRead,
//! MkDriveRead, and the image digest and copy local_image gives the local
//! sign, verify and grant calls.
#[path = "../../../../../src/syscall/microkernel/drive_read.rs"]
mod drive_read;
#[path = "../../../../../src/syscall/microkernel/errnos.rs"]
pub mod errnos;
/// The copies a capsule load takes of its artifacts and the bytes it holds
/// for them, as capsule_load ships them, and a view for the tests.
#[path = "../../../../../src/syscall/microkernel/capsule_load"]
pub mod capsule_load {
    mod bounds;
    mod copied;
    mod copy;
    mod held_bytes;
    mod hold;
    mod shelf;

    pub(crate) use bounds::Artifact;

    /// A copy of an artifact, kept on the shelf until it is taken or dropped.
    pub(crate) struct Kept(copied::Copied);

    impl Kept {
        /// The bytes, off the shelf.
        pub(crate) fn take(self) -> Result<Vec<u8>, i64> {
            self.0.take()
        }

        /// What `ok` says of the bytes, which stay kept.
        pub(crate) fn holds(&self, ok: impl FnOnce(&[u8]) -> bool) -> Result<bool, i64> {
            self.0.holds(ok)
        }

        /// A copy of nothing.
        pub(crate) fn empty() -> Self {
            Kept(copied::Copied::empty())
        }
    }

    /// `len` bytes of `kind` from `ptr`, as MkProcSpawn copies them.
    pub(crate) fn read_blob(kind: Artifact, ptr: u64, len: u32) -> Result<Kept, i64> {
        copy::read_blob(kind, ptr, len).map(Kept)
    }

    /// The bytes a spawn holds while it copies, until dropped.
    pub(crate) struct Hold {
        _held: held_bytes::Held<'static>,
    }

    /// Reserve the bytes of `blobs`, as a spawn does before it copies them.
    pub(crate) fn hold(blobs: &[(Artifact, u32)]) -> Result<Hold, i64> {
        hold::hold(blobs).map(|held| Hold { _held: held })
    }

    /// What a teardown of `pid` gives back: its copies and its holds.
    pub(crate) fn forget(pid: u32) {
        copied::forget(pid);
        hold::give_back(pid);
    }

    /// A ledger and a shelf of a test's own, read by the thread they hold
    /// for.
    #[cfg(test)]
    mod books {
        use super::{held_bytes, shelf};

        #[test]
        fn a_reservation_and_a_copy_are_held_for_their_thread_until_dropped() {
            let ledger = spin::Mutex::new(held_bytes::Ledger::new());
            let held = held_bytes::reserve(&ledger, 3, 3, || true, 100, |_, _| true);
            assert!(held.is_some());
            let mine = ledger.lock().held_by(3);
            let other = ledger.lock().held_by(4);
            assert_eq!((mine, other), (100, 0));
            drop(held);
            assert_eq!(ledger.lock().sum(), 0, "a dropped reservation is given back");
            let mut shelf = shelf::Shelf::new();
            let ticket = shelf.keep(3, || true, vec![1; 64]).ok();
            assert_eq!(shelf.held_by(3), 64);
            assert!(shelf.keep(5, || false, vec![1; 8]).is_err(), "nothing kept for the dead");
            assert_eq!(ticket.and_then(|t| shelf.close(t)).map(|b| b.len()), Some(64));
            assert_eq!(shelf.held_by(3), 0);
        }
    }
}
/// local_image as it ships, its digest/ beside it.
#[path = "../../../../../src/syscall/microkernel"]
pub mod image {
    mod local_image;

    /// The BLAKE3 of `len` bytes from `ptr`, read in chunks of at most 1 MiB.
    pub fn digest_in(ptr: u64, len: u64) -> Result<[u8; 32], i64> {
        local_image::digest_in(ptr, len)
    }

    /// `len` bytes from `ptr`, at most `cap`.
    pub fn copy_in(ptr: u64, len: u64, cap: usize) -> Result<alloc::vec::Vec<u8>, i64> {
        local_image::copy_in(ptr, len, cap)
    }

    /// Whether `caps` asks only for bits the caller holds.
    pub fn within_own_authority(caps: u64) -> bool {
        local_image::within_own_authority(caps)
    }
}
#[path = "../../../../../src/syscall/microkernel/ipc/payload_in.rs"]
mod payload_in;
#[path = "../../../../../src/syscall/microkernel/refusal_tally.rs"]
mod refusal_tally;
#[path = "../../../../../src/syscall/microkernel/store_errno.rs"]
mod store_errno;
#[path = "../../../../../src/syscall/microkernel/store_read.rs"]
mod store_read;

pub mod data;

use crate::ipc::nonos_channel::Payload;

/// The payload of an IPC send, reply or answer as the kernel copies it in.
pub fn ipc_copy_in(buf: u64, len: usize) -> Result<Payload, i64> {
    payload_in::copy_in(buf, len)
}

/// MkStoreRead of the sectors from `lba`, `len` bytes, into `user_ptr`.
pub fn store_read(lba: u64, user_ptr: u64, len: u64) -> i64 {
    store_read::sys_store_read(lba, user_ptr, len)
}

/// MkDriveRead of `len` bytes from sector `lba` of the drive of `role`.
pub fn drive_read(role: u64, lba: u64, user_ptr: u64, len: u64) -> i64 {
    drive_read::sys_drive_read(role, lba, user_ptr, len)
}
