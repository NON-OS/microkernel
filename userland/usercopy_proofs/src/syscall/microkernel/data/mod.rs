// NONOS Operating System (AGPL-3.0-or-later)
//! A read of the data volume into the caller, through its bounce buffer.
#[path = "../../../../../../src/syscall/microkernel/data/read_bounce.rs"]
mod read_bounce;

mod errno {
    use crate::fs::blockfs_volume::VolumeError;

    pub(super) fn errno(_: VolumeError) -> i64 {
        -5
    }
}

/// `buf_len` bytes of `name` at `offset` to `buf`, as MkDataRead reads them.
pub fn read_to_caller(name: &[u8], offset: u64, buf: u64, buf_len: u64) -> i64 {
    read_bounce::read_to_caller(name, offset, buf, buf_len)
}
