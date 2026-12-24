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

mod object {
    use crate::fs::blockfs_volume::{hold_open, object, touches, OBJECT_BYTE, OBJECT_MAX};
    use crate::heap::refusing;
    use crate::model::{bytes, Space, PAGE, USER_RW};
    use crate::syscall::caps::hold_user_files;
    use crate::syscall::microkernel::data::{
        sys_user_obj_drop, sys_user_obj_put, sys_user_obj_read, sys_user_obj_size,
    };
    use crate::syscall::microkernel::errnos::{ERRNO_FAULT, ERRNO_INVAL, ERRNO_NOMEM, ERRNO_PERM};

    const BASE: u64 = 0x40_0000;
    const MAX: u64 = OBJECT_MAX as u64;
    /// What the stand-in volume's refusals answer.
    const VOLUME: i64 = -5;

    fn page() -> (Space, u64) {
        let space = Space::fresh();
        let frame = space.map(BASE, PAGE, USER_RW, true);
        bytes(frame, PAGE).fill(3);
        (space, frame)
    }

    #[test]
    fn an_object_put_is_read_sized_and_dropped_as_its_bytes_say() {
        let (_space, frame) = page();
        assert_eq!(sys_user_obj_put(7, BASE, 100), 0);
        assert_eq!(object(7), Some((100, 300)), "the bytes of the caller reached the volume");
        assert_eq!(sys_user_obj_size(7), 100);
        assert_eq!(sys_user_obj_read(7, 0, BASE, 512), 100);
        assert!(bytes(frame, PAGE)[..100].iter().all(|&b| b == OBJECT_BYTE));
        assert!(bytes(frame, PAGE)[100..].iter().all(|&b| b == 3), "past what was read");
        assert_eq!(sys_user_obj_read(7, 100, BASE, 512), 0, "at its end");
        assert_eq!(sys_user_obj_put(8, 0, 0), 0, "an empty object needs no buffer");
        assert_eq!(object(8), Some((0, 0)));
        assert_eq!(sys_user_obj_drop(7), 0);
        assert_eq!(sys_user_obj_size(7), VOLUME);
        assert_eq!(sys_user_obj_drop(7), VOLUME);
        assert_eq!(sys_user_obj_read(7, 0, BASE, 512), VOLUME);
    }

    #[test]
    fn a_call_refused_by_its_words_asks_no_heap_and_reaches_no_volume() {
        let (_space, frame) = page();
        let before = touches();
        for (buf, len, want) in [
            (BASE, MAX + 1, ERRNO_INVAL),
            (BASE, u64::MAX, ERRNO_INVAL),
            (0, 1, ERRNO_INVAL),
            (BASE + PAGE, 512, ERRNO_FAULT),
            (BASE + PAGE - 512, 1024, ERRNO_FAULT),
            (0xFFFF_8000_0000_0000, 512, ERRNO_FAULT),
        ] {
            let (got, asked) = refusing(|| sys_user_obj_put(1, buf, len));
            assert_eq!((got, asked), (want, 0), "put buf {buf:#x} len {len}");
        }
        for (buf, len, want) in [
            (0, 512, ERRNO_INVAL),
            (BASE, 0, ERRNO_INVAL),
            (BASE, MAX + 1, ERRNO_INVAL),
            (BASE + PAGE, 512, ERRNO_FAULT),
            (BASE + PAGE - 512, 1024, ERRNO_FAULT),
            (u64::MAX - 63, 64, ERRNO_FAULT),
        ] {
            let (got, asked) = refusing(|| sys_user_obj_read(1, 0, buf, len));
            assert_eq!((got, asked), (want, 0), "read buf {buf:#x} len {len}");
        }
        assert_eq!(touches(), before, "no refused call reached the volume");
        assert_eq!(object(1), None);
        assert!(bytes(frame, PAGE).iter().all(|&b| b == 3));
    }

    #[test]
    fn without_user_files_or_a_volume_no_call_reaches_it() {
        let (_space, frame) = page();
        assert_eq!(sys_user_obj_put(2, BASE, 16), 0);
        let before = touches();
        for (hold, want) in [(false, ERRNO_PERM), (true, VOLUME)] {
            hold_user_files(hold);
            hold_open(false);
            let calls = [
                refusing(|| sys_user_obj_put(2, BASE, 64)),
                refusing(|| sys_user_obj_read(2, 0, BASE, 64)),
                refusing(|| sys_user_obj_size(2)),
                refusing(|| sys_user_obj_drop(2)),
            ];
            hold_user_files(true);
            hold_open(true);
            assert_eq!(calls, [(want, 0); 4], "user files {hold}");
        }
        assert_eq!(touches(), before);
        assert_eq!(object(2), Some((16, 48)), "the object stands as it was put");
        assert!(bytes(frame, PAGE).iter().all(|&b| b == 3));
    }

    #[test]
    fn a_call_the_heap_cannot_hold_is_enomem_and_reaches_no_volume() {
        let (_space, frame) = page();
        assert_eq!(sys_user_obj_put(3, BASE, 32), 0);
        let before = touches();
        let (got, asked) = refusing(|| sys_user_obj_put(3, BASE, 1024));
        assert_eq!((got, asked), (ERRNO_NOMEM, 1), "put");
        let (got, asked) = refusing(|| sys_user_obj_read(3, 0, BASE, 1024));
        assert_eq!((got, asked), (ERRNO_NOMEM, 1), "read");
        assert_eq!(touches(), before);
        assert_eq!(object(3), Some((32, 96)), "the refused put replaced nothing");
        assert!(bytes(frame, PAGE).iter().all(|&b| b == 3));
    }
}

mod image {
    use crate::heap::{live, refusing};
    use crate::model::{bytes, unmap, Space, BLOCK, PAGE, USER_RW};
    use crate::syscall::caps::hold_permissions;
    use crate::syscall::microkernel::errnos::{ERRNO_FAULT, ERRNO_INVAL, ERRNO_NOMEM};
    use crate::syscall::microkernel::image::{copy_in, digest_in, within_own_authority};

    const BASE: u64 = 0x40_0000;

    /// A space with one 2 MiB block from BASE, its bytes counting up.
    fn block() -> (Space, &'static mut [u8]) {
        let space = Space::fresh();
        let frame = space.map(BASE, BLOCK, USER_RW, true);
        let all = bytes(frame, BLOCK);
        for (i, b) in all.iter_mut().enumerate() {
            *b = (i % 251) as u8;
        }
        (space, all)
    }

    #[test]
    fn an_image_is_digested_whole_across_its_chunks() {
        let (_space, all) = block();
        for (at, len) in [(0, 1), (7, 4095), (100, (1 << 20) + 5000), (0, BLOCK)] {
            let want = *blake3::hash(&all[at as usize..(at + len) as usize]).as_bytes();
            assert_eq!(digest_in(BASE + at, len), Ok(want), "at {at} len {len}");
        }
    }

    #[test]
    fn a_length_out_of_bounds_asks_no_heap() {
        let (_space, _all) = block();
        for len in [0, (256 << 20) + 1, u64::MAX] {
            let (got, asked) = refusing(|| digest_in(BASE, len));
            assert_eq!((got, asked), (Err(ERRNO_INVAL), 0), "len {len}");
        }
        let (got, asked) = refusing(|| digest_in(BASE, 4096));
        assert_eq!((got, asked), (Err(ERRNO_NOMEM), 1), "a chunk the heap refuses");
    }

    #[test]
    fn an_image_the_caller_does_not_hold_is_efault_and_holds_nothing() {
        let (_space, _all) = block();
        let start = live();
        for (ptr, len) in [
            (BASE + BLOCK, 64),
            (BASE + BLOCK - 64, 128),
            (BASE, BLOCK + 1),
            (0, 64),
            (0xFFFF_8000_0000_0000, 4096),
            (u64::MAX - 63, 128),
        ] {
            assert_eq!(digest_in(ptr, len), Err(ERRNO_FAULT), "ptr {ptr:#x} len {len}");
            assert_eq!(live(), start, "ptr {ptr:#x} len {len}");
        }
    }

    #[test]
    fn an_image_unmapped_while_it_is_digested_is_efault() {
        let space = Space::fresh();
        space.map(BASE, PAGE, USER_RW, true);
        assert!(digest_in(BASE, PAGE).is_ok());
        space.on_serve(|n| {
            if n == 1 {
                unmap(BASE);
            }
        });
        assert_eq!(digest_in(BASE, PAGE), Err(ERRNO_FAULT), "unmapped before its read");
    }

    #[test]
    fn a_copy_in_refused_by_its_words_asks_no_heap() {
        let (_space, all) = block();
        for (ptr, len, cap, want) in [
            (BASE, 0, 64, ERRNO_INVAL),
            (BASE, 65, 64, ERRNO_INVAL),
            (BASE, u64::MAX, 64, ERRNO_INVAL),
            (BASE + BLOCK, 16, 64, ERRNO_FAULT),
            (BASE + BLOCK - 8, 16, 64, ERRNO_FAULT),
            (0, 16, 64, ERRNO_FAULT),
        ] {
            let (got, asked) = refusing(|| copy_in(ptr, len, cap));
            assert_eq!((got, asked), (Err(want), 0), "ptr {ptr:#x} len {len} cap {cap}");
        }
        let (got, asked) = refusing(|| copy_in(BASE, 64, 64));
        assert_eq!((got, asked), (Err(ERRNO_NOMEM), 1));
        assert_eq!(copy_in(BASE + 3, 64, 64).as_deref(), Ok(&all[3..67]));
    }

    #[test]
    fn a_caller_asks_only_the_bits_it_holds() {
        hold_permissions(0b1010);
        let asked = [0, 0b1000, 0b0010, 0b1010, 0b0100, 0b1110, u64::MAX];
        let got = asked.map(within_own_authority);
        hold_permissions(0);
        assert_eq!(got, [true, true, true, true, false, false, false]);
        assert!(within_own_authority(0));
        assert!(!within_own_authority(1));
    }
}

mod feed {
    use crate::fs::blockfs_volume::{stream, stream_open};
    use crate::heap::refusing;
    use crate::model::{bytes, unmap, Space, PAGE, USER_RW};
    use crate::syscall::caps::hold_stream_import;
    use crate::syscall::microkernel::data::sys_data_feed;
    use crate::syscall::microkernel::errnos::{ERRNO_FAULT, ERRNO_INVAL, ERRNO_NOMEM, ERRNO_PERM};

    const BASE: u64 = 0x40_0000;
    /// Pages mapped from BASE: two pieces of 64 KiB and a page more.
    const PAGES: u64 = 33;

    /// A space of PAGES pages, each byte 1, and a stream begun for 1 MiB.
    fn fed() -> Space {
        let space = Space::fresh();
        for i in 0..PAGES {
            bytes(space.map(BASE + i * PAGE, PAGE, USER_RW, true), PAGE).fill(1);
        }
        stream_open(Some(1 << 20));
        space
    }

    #[test]
    fn a_feed_seals_every_byte_of_the_caller_piece_by_piece() {
        let _space = fed();
        let len = PAGES * PAGE - 100;
        assert_eq!(sys_data_feed(BASE + 50, len, 0), len as i64);
        assert_eq!(stream(), Some((len, len)), "every byte, once");
        assert_eq!(sys_data_feed(BASE, 10, 2), len as i64 + 10, "put down with its mark");
        assert_eq!(stream(), None);
        assert_eq!(sys_data_feed(BASE, 10, 0), ERRNO_INVAL, "no stream begun");
    }

    #[test]
    fn a_feed_refused_by_its_words_asks_no_heap_and_seals_nothing() {
        let _space = fed();
        let end = BASE + PAGES * PAGE;
        for (buf, len, fin, want) in [
            (BASE, (1 << 20) + 1, 0, ERRNO_INVAL),
            (BASE, u64::MAX, 0, ERRNO_INVAL),
            (BASE, 16, 3, ERRNO_INVAL),
            (BASE, 0, 0, ERRNO_INVAL),
            (0, 16, 0, ERRNO_INVAL),
            (end, 16, 0, ERRNO_FAULT),
            (end - 8, 16, 0, ERRNO_FAULT),
            (BASE, PAGES * PAGE + 1, 0, ERRNO_FAULT),
            (0xFFFF_8000_0000_0000, 16, 0, ERRNO_FAULT),
            (u64::MAX - 7, 16, 0, ERRNO_FAULT),
        ] {
            let (got, asked) = refusing(|| sys_data_feed(buf, len, fin));
            assert_eq!((got, asked), (want, 0), "buf {buf:#x} len {len} end {fin}");
        }
        hold_stream_import(false);
        let (got, asked) = refusing(|| sys_data_feed(BASE, 16, 0));
        hold_stream_import(true);
        assert_eq!((got, asked), (ERRNO_PERM, 0), "no StreamImport");
        assert_eq!(stream(), Some((0, 0)), "nothing was sealed");
    }

    #[test]
    fn a_piece_the_heap_cannot_hold_is_enomem_and_seals_nothing() {
        let _space = fed();
        let (got, asked) = refusing(|| sys_data_feed(BASE, 2 * PAGE, 0));
        assert_eq!((got, asked), (ERRNO_NOMEM, 1));
        assert_eq!(stream(), Some((0, 0)));
        assert_eq!(sys_data_feed(BASE, 2 * PAGE, 0), 2 * PAGE as i64);
    }

    #[test]
    fn a_piece_unmapped_under_the_feed_is_efault_after_the_pieces_before_it() {
        let space = fed();
        // Taken out once the first piece is sealed, before the second is read.
        space.on_serve(|_| {
            if stream() == Some((16 * PAGE, 16 * PAGE)) {
                unmap(BASE + 20 * PAGE);
            }
        });
        assert_eq!(sys_data_feed(BASE, PAGES * PAGE, 0), ERRNO_FAULT);
        assert_eq!(stream(), Some((16 * PAGE, 16 * PAGE)), "the first piece alone");
    }
}

mod crypto_vec {
    use crate::heap::refusing;
    use crate::model::{bytes, Space, PAGE, USER_RW};
    use crate::syscall::dispatch::crypto::read_vec;

    const BASE: u64 = 0x40_0000;
    const MAX: usize = 1 << 20;

    fn page() -> Space {
        let space = Space::fresh();
        bytes(space.map(BASE, PAGE, USER_RW, true), PAGE).fill(9);
        space
    }

    #[test]
    fn a_vector_reader_refused_by_its_words_or_range_asks_no_heap() {
        let _space = page();
        for (ptr, len, want) in [
            (0, 16, -22),
            (BASE, 0, -22),
            (BASE, MAX as u64 + 1, -22),
            (BASE + PAGE, 16, -14),
            (BASE + PAGE - 8, 16, -14),
            (BASE, MAX as u64, -14),
            (0xFFFF_8000_0000_0000, 16, -14),
            (u64::MAX - 7, 16, -14),
        ] {
            for (i, (got, asked)) in
                (0..2).map(|i| refusing(|| read_vec(ptr, len, MAX)[i].clone())).enumerate()
            {
                assert_eq!((got, asked), (Err(want), 0), "reader {i} ptr {ptr:#x} len {len}");
            }
        }
    }

    #[test]
    fn a_vector_the_heap_cannot_hold_is_enomem() {
        let _space = page();
        let (got, asked) = refusing(|| read_vec(BASE, PAGE, MAX));
        assert_eq!(got, [Err(-12), Err(-12)]);
        assert_eq!(asked, 2, "each reader asked once");
        assert_eq!(read_vec(BASE + 1, 100, MAX), [Ok(vec![9u8; 100]), Ok(vec![9u8; 100])]);
    }
}
