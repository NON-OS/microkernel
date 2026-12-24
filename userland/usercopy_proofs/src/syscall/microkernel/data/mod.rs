// NONOS Operating System (AGPL-3.0-or-later)
//! A read of the data volume into the caller, through its bounce buffer,
//! the person's objects: MkUserObjPut, Read, Size and Drop, and MkDataFeed.
#[path = "../../../../../../src/syscall/microkernel/data/feed.rs"]
mod feed;
#[path = "../../../../../../src/syscall/microkernel/data/feed_errno.rs"]
mod feed_errno;
#[path = "../../../../../../src/syscall/microkernel/data/feed_piece.rs"]
mod feed_piece;
#[path = "../../../../../../src/syscall/microkernel/data/read_bounce.rs"]
mod read_bounce;
#[path = "../../../../../../src/syscall/microkernel/data/user_obj.rs"]
mod user_obj;

pub use feed::sys_data_feed;
pub use user_obj::{sys_user_obj_drop, sys_user_obj_put, sys_user_obj_read, sys_user_obj_size};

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
