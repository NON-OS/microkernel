// NONOS Operating System (AGPL-3.0-or-later)
//! Each buffer a system call takes fallibly, driven to its refusal: the
//! heap refuses every allocation of the thread (crate::heap), and the call
//! answers ENOMEM, moves no byte of the caller's and reads nothing, where
//! an infallible allocation would have ended in the OOM path. A range the
//! caller does not hold is refused before any allocation is asked for.

use crate::fs::blockfs_volume::reads;
use crate::heap::refusing;
use crate::ipc::nonos_channel::{copy, Payload};
use crate::model::{bytes, Space, PAGE, USER_RW};
use crate::syscall::microkernel::data::read_to_caller;
use crate::syscall::microkernel::errnos::{ERRNO_FAULT, ERRNO_NOMEM};
use crate::syscall::microkernel::ipc_copy_in;
use crate::usercopy::{take_buffer, UsercopyError};

const BASE: u64 = 0x40_0000;

#[test]
fn an_ipc_payload_the_heap_cannot_hold_is_enomem() {
    let space = Space::fresh();
    let frame = space.map(BASE, PAGE, USER_RW, true);
    bytes(frame, PAGE).fill(7);
    let (got, asked) = refusing(|| ipc_copy_in(BASE, PAGE as usize).err());
    assert_eq!(got, Some(ERRNO_NOMEM));
    assert_eq!(asked, 1, "one buffer was asked for, and refused");
    let Ok(payload) = ipc_copy_in(BASE, PAGE as usize) else { panic!("a heap that holds it") };
    assert!(payload.iter().all(|&b| b == 7) && payload.len() == PAGE as usize);
}

#[test]
fn an_ipc_payload_outside_the_caller_is_refused_before_the_heap_is_asked() {
    let _space = Space::fresh();
    let (got, asked) = refusing(|| ipc_copy_in(BASE, 64).err());
    assert_eq!((got, asked), (Some(ERRNO_FAULT), 0));
}

#[test]
fn a_read_the_heap_cannot_bounce_is_enomem_and_reads_nothing() {
    let space = Space::fresh();
    let frame = space.map(BASE, PAGE, USER_RW, true);
    bytes(frame, PAGE).fill(3);
    let before = reads();
    let (got, asked) = refusing(|| read_to_caller(b"/notes", 0, BASE, PAGE));
    assert_eq!((got, asked), (ERRNO_NOMEM, 1));
    assert_eq!(reads(), before, "the volume was not read");
    assert!(bytes(frame, PAGE).iter().all(|&b| b == 3), "no byte of the caller moved");
    assert_eq!(read_to_caller(b"/notes", 0, BASE, PAGE), PAGE as i64);
    assert!(bytes(frame, PAGE).iter().all(|&b| b == 0x5A));
}

#[test]
fn the_buffers_the_copy_paths_take_are_refused_the_same_way() {
    let (taken, asked) = refusing(|| take_buffer(PAGE as usize).err());
    assert_eq!((taken, asked), (Some(UsercopyError::SizeTooLarge), 1));
    assert_eq!(i64::from(i32::from(UsercopyError::SizeTooLarge)), ERRNO_NOMEM);
    let (zeroed, asked) = refusing(|| Payload::try_zeroed(64).is_none());
    assert_eq!((zeroed, asked), (true, 1));
    let (copied, asked) = refusing(|| copy(&[1, 2, 3]).is_err());
    assert_eq!((copied, asked), (true, 1));
    assert_eq!(take_buffer(PAGE as usize).map(|b| b.capacity() >= PAGE as usize), Ok(true));
}
