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

mod store {
    use crate::hardware::block_device::{copy_holds, reads, refuse, BlockDeviceError};
    use crate::heap::refusing;
    use crate::model::{bytes, Space, PAGE, USER_RW};
    use crate::syscall::caps::hold_store_write;
    use crate::syscall::microkernel::errnos::{
        ERRNO_ACCES, ERRNO_FAULT, ERRNO_INVAL, ERRNO_NODEV, ERRNO_NOMEM, ERRNO_PERM, ERRNO_TIMEDOUT,
    };
    use crate::syscall::microkernel::store_read;

    const BASE: u64 = 0x40_0000;
    const LBA: u64 = 300;
    const PLAN: u64 = 245_760;

    fn page() -> (Space, u64) {
        let space = Space::fresh();
        let frame = space.map(BASE, PAGE, USER_RW, true);
        bytes(frame, PAGE).fill(3);
        (space, frame)
    }

    #[test]
    fn a_read_the_heap_cannot_hold_is_enomem_and_reaches_no_device() {
        let (_space, frame) = page();
        let before = reads();
        let (got, asked) = refusing(|| store_read(LBA, BASE, 1024));
        assert_eq!((got, asked), (ERRNO_NOMEM, 1));
        assert_eq!(reads(), before, "no device was read");
        assert!(bytes(frame, PAGE).iter().all(|&b| b == 3), "no byte of the caller moved");
        assert_eq!(store_read(LBA, BASE, 1024), 1024);
        assert!(bytes(frame, PAGE)[..1024].iter().all(|&b| b == 0xA7));
        assert!(bytes(frame, PAGE)[1024..].iter().all(|&b| b == 3));
    }

    #[test]
    fn every_refusal_comes_before_the_heap_is_asked_or_a_device_read() {
        let (_space, frame) = page();
        let before = reads();
        for (lba, ptr, len, want) in [
            (LBA, 0, 512, ERRNO_INVAL),
            (LBA, BASE, 0, ERRNO_INVAL),
            (LBA, BASE, 513, ERRNO_INVAL),
            (LBA, BASE, 32 * 1024 + 512, ERRNO_INVAL),
            (255, BASE, 512, ERRNO_INVAL),
            (PLAN, BASE, 512, ERRNO_INVAL),
            (PLAN - 1, BASE, 1024, ERRNO_INVAL),
            (u64::MAX, BASE, 512, ERRNO_INVAL),
            (LBA, BASE + PAGE, 512, ERRNO_FAULT),
            (LBA, BASE + PAGE - 512, 1024, ERRNO_FAULT),
            (LBA, 0xFFFF_8000_0000_0000, 512, ERRNO_FAULT),
        ] {
            let (got, asked) = refusing(|| store_read(lba, ptr, len));
            assert_eq!((got, asked), (want, 0), "lba {lba} ptr {ptr:#x} len {len}");
        }
        hold_store_write(false);
        let (got, asked) = refusing(|| store_read(LBA, BASE, 512));
        hold_store_write(true);
        assert_eq!((got, asked), (ERRNO_PERM, 0), "no StoreWrite");
        assert_eq!(reads(), before);
        assert!(bytes(frame, PAGE).iter().all(|&b| b == 3));
    }

    #[test]
    fn a_device_that_refuses_answers_its_errno_and_moves_no_byte() {
        let (_space, frame) = page();
        for (e, want) in [
            (BlockDeviceError::Dead, ERRNO_NODEV),
            (BlockDeviceError::AccessDenied, ERRNO_ACCES),
            (BlockDeviceError::NotReady, ERRNO_TIMEDOUT),
            (BlockDeviceError::OutOfRange, ERRNO_INVAL),
            (BlockDeviceError::DeviceFailure, ERRNO_FAULT),
        ] {
            refuse(Some(e));
            assert_eq!(store_read(LBA, BASE, 512), want, "{e:?}");
            assert_eq!(store_read(LBA, BASE, 512), want, "{e:?} again");
        }
        refuse(None);
        assert!(bytes(frame, PAGE).iter().all(|&b| b == 3));
    }

    #[test]
    fn a_read_the_copy_in_ram_holds_is_answered_from_it() {
        let (_space, frame) = page();
        copy_holds(true);
        assert_eq!(store_read(LBA, BASE, 512), 512);
        copy_holds(false);
        assert!(bytes(frame, PAGE)[..512].iter().all(|&b| b == 0xC5));
    }
}

mod drive {
    use crate::hardware::block_device::data_drive::{plug, unplug};
    use crate::hardware::block_device::{reads, refuse, BlockDeviceError};
    use crate::heap::refusing;
    use crate::model::{bytes, Space, PAGE, USER_RW};
    use crate::syscall::caps::hold_drive_roles;
    use crate::syscall::microkernel::drive_read;
    use crate::syscall::microkernel::errnos::{
        ERRNO_ACCES, ERRNO_FAULT, ERRNO_INVAL, ERRNO_NODEV, ERRNO_NOMEM, ERRNO_PERM,
    };

    const BASE: u64 = 0x40_0000;
    const MODELS: u64 = 2;
    const SECTORS: u64 = 64;

    /// A space with one page, and a models drive of SECTORS sectors.
    fn drive() -> (Space, u64) {
        let space = Space::fresh();
        let frame = space.map(BASE, PAGE, USER_RW, true);
        bytes(frame, PAGE).fill(3);
        let mut sector0 = [0u8; 512];
        sector0[..8].copy_from_slice(b"NONOSPKD");
        sector0[12..16].copy_from_slice(&2u32.to_le_bytes());
        assert_eq!(plug(&sector0, 9, SECTORS), Some(true));
        (space, frame)
    }

    #[test]
    fn a_read_the_heap_cannot_hold_is_enomem_and_reaches_no_disk() {
        let (_space, frame) = drive();
        let before = reads();
        let (got, asked) = refusing(|| drive_read(MODELS, 0, BASE, 1024));
        assert_eq!((got, asked), (ERRNO_NOMEM, 1));
        assert_eq!(reads(), before);
        assert!(bytes(frame, PAGE).iter().all(|&b| b == 3));
        assert_eq!(drive_read(MODELS, 0, BASE, 1024), 1024);
        assert!(bytes(frame, PAGE)[..1024].iter().all(|&b| b == 0xA7));
    }

    #[test]
    fn a_call_refused_by_its_words_asks_no_heap_and_reads_no_disk() {
        let (_space, frame) = drive();
        let before = reads();
        for (role, ptr, len, want) in [
            (256, BASE, 512, ERRNO_INVAL),
            (u64::MAX, BASE, 512, ERRNO_INVAL),
            (MODELS, 0, 512, ERRNO_INVAL),
            (MODELS, BASE, 0, ERRNO_INVAL),
            (MODELS, BASE, 100, ERRNO_INVAL),
            (MODELS, BASE, 32 * 1024 + 512, ERRNO_INVAL),
            (MODELS, BASE + PAGE, 512, ERRNO_FAULT),
            (MODELS, BASE + PAGE - 512, 1024, ERRNO_FAULT),
            (0, BASE, 512, ERRNO_PERM),
            (3, BASE, 512, ERRNO_PERM),
        ] {
            let (got, asked) = refusing(|| drive_read(role, 0, ptr, len));
            assert_eq!((got, asked), (want, 0), "role {role} ptr {ptr:#x} len {len}");
        }
        hold_drive_roles(0);
        let (got, asked) = refusing(|| drive_read(MODELS, 0, BASE, 512));
        hold_drive_roles(0b110);
        assert_eq!((got, asked), (ERRNO_PERM, 0), "no right to the role");
        assert_eq!(reads(), before);
        assert!(bytes(frame, PAGE).iter().all(|&b| b == 3));
    }

    #[test]
    fn a_read_past_the_drive_or_of_no_drive_moves_no_byte() {
        let (_space, frame) = drive();
        let before = reads();
        assert_eq!(
            drive_read(MODELS, SECTORS - 1, BASE, 1024),
            ERRNO_INVAL,
            "past its last sector"
        );
        assert_eq!(drive_read(MODELS, u64::MAX, BASE, 512), ERRNO_INVAL);
        assert_eq!(drive_read(1, 0, BASE, 512), ERRNO_NODEV, "no packages drive");
        unplug(2);
        assert_eq!(drive_read(MODELS, 0, BASE, 512), ERRNO_NODEV, "its drive is gone");
        assert_eq!(reads(), before, "no disk was read");
        assert!(bytes(frame, PAGE).iter().all(|&b| b == 3));
    }

    #[test]
    fn a_disk_that_refuses_answers_its_errno_and_moves_no_byte() {
        let (_space, frame) = drive();
        for (e, want) in
            [(BlockDeviceError::Dead, ERRNO_NODEV), (BlockDeviceError::AccessDenied, ERRNO_ACCES)]
        {
            refuse(Some(e));
            assert_eq!(drive_read(MODELS, 0, BASE, 512), want, "{e:?}");
        }
        refuse(None);
        assert!(bytes(frame, PAGE).iter().all(|&b| b == 3));
    }

    #[test]
    fn a_first_sector_that_names_no_role_is_no_drive() {
        let mut sector0 = [0u8; 512];
        assert_eq!(plug(&sector0, 1, 8), None, "no magic");
        sector0[..8].copy_from_slice(b"NONOSPKD");
        sector0[12..16].copy_from_slice(&7u32.to_le_bytes());
        assert_eq!(plug(&sector0, 1, 8), None, "no such role");
        sector0[12..16].copy_from_slice(&1u32.to_le_bytes());
        assert_eq!(plug(&sector0, 1, 8), Some(true));
        assert_eq!(plug(&sector0, 2, 8), Some(false), "the role has its drive");
    }
}
