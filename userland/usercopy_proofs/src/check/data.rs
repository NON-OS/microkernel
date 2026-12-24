// NONOS Operating System (AGPL-3.0-or-later)
//! `data_calls` lays a window of user pages as `paths` does, and makes the
//! user object calls, MkDataFeed, the crypto calls' vector readers, the
//! artifact copies of MkProcSpawn and local_image's copy and digest over
//! ranges near it: each answer is the one
//! the call's words, the policy and the page states give, a put or a feed
//! keeps exactly the caller's bytes, a read writes exactly what it answers
//! and no other byte, and a refused call moves no byte either way.

use super::{at, expected, lay, length, snapshot, start, Draw, USER_END};
use crate::fs::blockfs_volume::{empty, object, stream, stream_open, OBJECT_BYTE, OBJECT_MAX};
use crate::model::{Space, PAGE};
use crate::syscall::dispatch::crypto::read_vec;
use crate::syscall::microkernel::capsule_load::{forget, hold, read_blob, Artifact, Kept};
use crate::syscall::microkernel::data::{
    sys_data_feed, sys_user_obj_drop, sys_user_obj_put, sys_user_obj_read, sys_user_obj_size,
};
use crate::syscall::microkernel::errnos::{ERRNO_FAULT, ERRNO_INVAL};
use crate::syscall::microkernel::image::{copy_in, digest_in};

/// What the stand-in volume's refusals answer.
const VOLUME: i64 = -5;
/// The longest image local_image digests, and the chunk it reads at once.
const MAX_ELF: u64 = 256 << 20;
const CHUNK: usize = 1 << 20;
/// The most one MkDataFeed seals.
const FEED_MAX: usize = 1 << 20;
/// Every artifact a spawn copies.
const KINDS: [Artifact; 5] =
    [Artifact::Elf, Artifact::Cert, Artifact::Manifest, Artifact::Trailer, Artifact::Args];

/// One drawn window and calls on it.
pub fn data_calls(data: &[u8]) {
    let mut d = Draw(data);
    let space = Space::fresh();
    empty();
    stream_open(Some(u64::MAX));
    forget(crate::process::current_pid().unwrap_or(0));
    let base = match d.below(3) {
        0 => 0x40_0000,
        1 => (USER_END + 1) - super::WINDOW * PAGE,
        _ => 0,
    };
    let laid = lay(&space, base, &mut d);
    let states = |va| super::state_at(&laid, va);
    let range = |addr: u64, len: usize| -> Vec<u8> {
        (0..len as u64).map(|i| at(&laid, addr + i).expect("a mapped byte")).collect()
    };
    for _ in 0..12 {
        let (addr, len) = (start(base, &mut d), length(&mut d));
        let id = d.below(4);
        let before = snapshot(&laid);
        let mut wrote = 0..0;
        match d.below(9) {
            0 => {
                let had = object(id);
                let rc = sys_user_obj_put(id, addr, len as u64);
                if len > OBJECT_MAX || (len > 0 && addr == 0) {
                    assert_eq!((rc, object(id)), (ERRNO_INVAL, had), "put {addr:#x}+{len}");
                } else if len > 0 && expected(states, addr, len, false).is_err() {
                    assert_eq!((rc, object(id)), (ERRNO_FAULT, had), "put {addr:#x}+{len}");
                } else {
                    let sum = range(addr, len).iter().map(|&b| u64::from(b)).sum();
                    assert_eq!((rc, object(id)), (0, Some((len as u64, sum))), "put");
                }
            }
            1 => {
                let offset = d.below(2 * PAGE);
                let rc = sys_user_obj_read(id, offset, addr, len as u64);
                if addr == 0 || len == 0 || len > OBJECT_MAX {
                    assert_eq!(rc, ERRNO_INVAL, "read {addr:#x}+{len}");
                } else if expected(states, addr, len, true).is_err() {
                    assert_eq!(rc, ERRNO_FAULT, "read {addr:#x}+{len}");
                } else if let Some((size, _)) = object(id) {
                    let n = size.saturating_sub(offset).min(len as u64);
                    assert_eq!(rc, n as i64, "read of {size} from {offset}");
                    wrote = addr..addr + n;
                } else {
                    assert_eq!(rc, VOLUME, "read of no object");
                }
            }
            2 => {
                let want = object(id).map_or(VOLUME, |(size, _)| size as i64);
                assert_eq!(sys_user_obj_size(id), want);
            }
            3 => {
                let want = if object(id).is_some() { 0 } else { VOLUME };
                assert_eq!((sys_user_obj_drop(id), object(id)), (want, None));
            }
            4 => {
                let had = stream();
                let rc = sys_data_feed(addr, len as u64, 0);
                if len == 0 || len > FEED_MAX || addr == 0 {
                    assert_eq!((rc, stream()), (ERRNO_INVAL, had), "feed {addr:#x}+{len}");
                } else if expected(states, addr, len, false).is_err() {
                    assert_eq!((rc, stream()), (ERRNO_FAULT, had), "feed {addr:#x}+{len}");
                } else {
                    let (was, sum) = had.expect("a stream begun");
                    let sum = sum + range(addr, len).iter().map(|&b| u64::from(b)).sum::<u64>();
                    let now = was + len as u64;
                    assert_eq!((rc, stream()), (now as i64, Some((now, sum))), "feed");
                }
            }
            5 => {
                let kind = KINDS[d.below(5) as usize];
                let n = len.min(u32::MAX as usize) as u32;
                let _held = hold(&[(kind, n)]);
                let got = read_blob(kind, addr, n);
                if n == 0 || n as usize > kind.max() {
                    assert!(matches!(got, Err(ERRNO_INVAL)), "{kind:?} {addr:#x}+{len}");
                } else if expected(states, addr, len, false).is_err() {
                    assert!(matches!(got, Err(ERRNO_FAULT)), "{kind:?} {addr:#x}+{len}");
                } else {
                    let kept = got.unwrap_or_else(|e| panic!("{kind:?} {addr:#x}+{len}: {e}"));
                    assert_eq!(kept.holds(|b| b.len() == len), Ok(true));
                    assert_eq!(kept.take(), Ok(range(addr, len)), "{kind:?} {addr:#x}+{len}");
                }
                assert_eq!(Kept::empty().take(), Ok(Vec::new()));
            }
            8 => {
                let max = 1 + d.below(3 * PAGE) as usize;
                let want = if addr == 0 || len == 0 || len > max {
                    Err(-22)
                } else if expected(states, addr, len, false).is_err() {
                    Err(-14)
                } else {
                    Ok(range(addr, len))
                };
                let got = read_vec(addr, len as u64, max);
                assert_eq!(got, [want.clone(), want], "read_vec {addr:#x}+{len} max {max}");
            }
            6 => {
                let cap = 1 + d.below(3 * PAGE) as usize;
                let got = copy_in(addr, len as u64, cap);
                if len == 0 || len > cap {
                    assert_eq!(got, Err(ERRNO_INVAL), "copy_in {addr:#x}+{len} cap {cap}");
                } else if expected(states, addr, len, false).is_err() {
                    assert_eq!(got, Err(ERRNO_FAULT), "copy_in {addr:#x}+{len}");
                } else {
                    assert_eq!(got, Ok(range(addr, len)), "copy_in {addr:#x}+{len}");
                }
            }
            _ => {
                let got = digest_in(addr, len as u64);
                if len == 0 || len as u64 > MAX_ELF {
                    assert_eq!(got, Err(ERRNO_INVAL), "digest {addr:#x}+{len}");
                } else if expected(states, addr, len.min(CHUNK), false).is_err() {
                    assert_eq!(got, Err(ERRNO_FAULT), "digest {addr:#x}+{len}");
                } else {
                    assert!(len <= CHUNK, "a window holds no more than one chunk");
                    let want = *blake3::hash(&range(addr, len)).as_bytes();
                    assert_eq!(got, Ok(want), "digest {addr:#x}+{len}");
                }
            }
        }
        let mut want = before;
        for (page, bytes) in laid.iter().zip(&mut want) {
            let end = page.va + bytes.len() as u64;
            let (from, to) = (wrote.start.clamp(page.va, end), wrote.end.clamp(page.va, end));
            bytes[(from - page.va) as usize..(to - page.va) as usize].fill(OBJECT_BYTE);
        }
        assert!(snapshot(&laid) == want, "a byte moved that the call did not answer for");
    }
}
