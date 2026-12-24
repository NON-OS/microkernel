// NONOS Operating System (AGPL-3.0-or-later)
//! The call paths mounted here driven with random arguments, on one thread
//! and on eight: the crypto calls' array and vector readers and their
//! result writers, the payload an IPC send copies in, the bounce of a data
//! read, MkStoreRead, MkDriveRead, the four user object calls, MkDataFeed,
//! the image digest and copy of local_image and the usercopy take_buffer,
//! over a space with pages mapped and pages not. No call panics, each
//! refusal is EINVAL, EFAULT or ENOMEM, an answer reads or writes only what
//! it says, and the heap of the thread is back where it started once the
//! answers are dropped.

use crate::hardware::block_device::data_drive::plug;
use crate::heap::live;
use crate::model::{bytes, Space, PAGE, USER_RW};
use crate::syscall::dispatch::crypto::{read_array32, read_vec, write};
use crate::syscall::microkernel::data::{
    read_to_caller, sys_data_feed, sys_user_obj_drop, sys_user_obj_put, sys_user_obj_read,
    sys_user_obj_size,
};
use crate::syscall::microkernel::image::{copy_in, digest_in};
use crate::syscall::microkernel::{drive_read, ipc_copy_in, store_read};
use crate::usercopy::take_buffer;
use std::thread;

const BASE: u64 = 0x40_0000;
/// Pages mapped from BASE; the one after them is not.
const MAPPED: u64 = 4;
const CALLS: usize = 4_000;
const REFUSALS: [i64; 3] = [-22, -14, -12];

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    /// An address a caller may pass: in the mapped run, across its end,
    /// past it, null, in the kernel half or at the top.
    fn ptr(&mut self) -> u64 {
        let r = self.next();
        match r % 8 {
            0 => 0,
            1 => BASE + MAPPED * PAGE - (r >> 8) % 64,
            2 => BASE + MAPPED * PAGE + (r >> 8) % PAGE,
            3 => 0xFFFF_8000_0000_0000 | (r >> 20),
            4 => u64::MAX - (r >> 8) % 64,
            _ => BASE + (r >> 8) % (MAPPED * PAGE),
        }
    }

    /// A length a caller may pass, up to and past every cap.
    fn len(&mut self) -> u64 {
        let r = self.next();
        match r % 6 {
            0 => 0,
            1 => 1 + (r >> 8) % 64,
            2 => PAGE,
            3 => (r >> 8) % (2 * MAPPED * PAGE),
            4 => (1 << 20) + (r >> 8) % 3,
            _ => r >> 8,
        }
    }
}

fn refused(rc: i64, what: &str) {
    assert!(rc >= 0 || REFUSALS.contains(&rc), "{what}: {rc} is no refusal the call defines");
}

fn run(seed: u64) {
    let space = Space::fresh();
    let frame = space.map(BASE, PAGE, USER_RW, true);
    for i in 1..MAPPED {
        space.map(BASE + i * PAGE, PAGE, USER_RW, true);
    }
    bytes(frame, PAGE).fill(0x5A);
    let mut sector0 = [0u8; 512];
    sector0[..8].copy_from_slice(b"NONOSPKD");
    sector0[12..16].copy_from_slice(&2u32.to_le_bytes());
    let _ = plug(&sector0, 1, 64);
    crate::fs::blockfs_volume::stream_open(Some(u64::MAX));
    let mut rng = Rng(seed | 1);
    let start = live();
    for _ in 0..CALLS {
        let (ptr, len) = (rng.ptr(), rng.len());
        match rng.next() % 11 {
            0 => {
                for got in read_array32(ptr) {
                    refused(got.err().unwrap_or(0), "read_array");
                }
            }
            1 => {
                let max = 4096;
                for got in read_vec(ptr, len, max) {
                    match got {
                        Ok(v) => assert!(
                            v.len() as u64 == len && len as usize <= max,
                            "read_vec read {}",
                            v.len()
                        ),
                        Err(e) => refused(e, "read_vec"),
                    }
                }
            }
            2 => {
                let out = vec![7u8; (len % 512) as usize];
                for rc in write(ptr, &out) {
                    assert!(
                        rc == out.len() as i64 || REFUSALS.contains(&rc),
                        "write answered {rc}"
                    );
                }
            }
            3 => match ipc_copy_in(ptr, (len % (2 << 20)) as usize) {
                Ok(p) => assert_eq!(p.len() as u64, len % (2 << 20)),
                Err(e) => refused(e, "ipc copy_in"),
            },
            4 => {
                let rc = read_to_caller(b"/n", 0, ptr, len % (1 << 16));
                assert!(
                    rc == (len % (1 << 16)) as i64 || REFUSALS.contains(&rc),
                    "data read answered {rc}"
                );
            }
            5 => {
                let lba = 200 + rng.next() % 250_000;
                let rc = store_read(lba, ptr, len % (40 * 1024));
                assert!(
                    rc == (len % (40 * 1024)) as i64
                        || [-1, -5, -13, -110].contains(&rc)
                        || REFUSALS.contains(&rc),
                    "store read answered {rc}"
                );
            }
            6 => {
                let (role, lba) = (rng.next() % 4, rng.next() % 80);
                let rc = drive_read(role, lba, ptr, len % (40 * 1024));
                assert!(
                    rc == (len % (40 * 1024)) as i64
                        || [-1, -19].contains(&rc)
                        || REFUSALS.contains(&rc),
                    "drive read answered {rc}"
                );
            }
            7 => {
                let id = rng.next() % 12;
                let rc = match rng.next() % 4 {
                    0 => sys_user_obj_put(id, ptr, len),
                    1 => {
                        let rc = sys_user_obj_read(id, rng.next() % 4096, ptr, len);
                        assert!(rc <= len as i64, "object read answered {rc} for {len}");
                        rc
                    }
                    2 => sys_user_obj_size(id),
                    _ => sys_user_obj_drop(id),
                };
                assert!(rc >= 0 || rc == -5 || REFUSALS.contains(&rc), "object call answered {rc}");
            }
            8 => {
                if let Err(e) = digest_in(ptr, len) {
                    refused(e, "image digest");
                }
                match copy_in(ptr, len, 4096) {
                    Ok(v) => {
                        assert!(v.len() as u64 == len && len <= 4096, "copy_in read {}", v.len())
                    }
                    Err(e) => refused(e, "image copy_in"),
                }
            }
            9 => {
                let rc = sys_data_feed(ptr, len, rng.next() % 4);
                assert!(
                    rc >= 0 || [-1, -5, -27, -115].contains(&rc) || REFUSALS.contains(&rc),
                    "feed answered {rc}"
                );
            }
            _ => {
                if let Ok(b) = take_buffer((len % (1 << 20)) as usize) {
                    assert!(b.capacity() as u64 >= len % (1 << 20));
                }
            }
        }
        assert_eq!(live(), start, "the heap of the thread holds more than it did before the call");
    }
}

#[test]
fn random_calls_on_one_thread_answer_a_defined_refusal_and_hold_nothing() {
    run(0x9E37_79B9_7F4A_7C15);
}

#[test]
fn random_calls_on_eight_threads_answer_a_defined_refusal_and_hold_nothing() {
    let threads: Vec<_> =
        (0..8u64).map(|t| thread::spawn(move || run(0xD1B5_4A32_D192_ED03 ^ (t << 32)))).collect();
    for t in threads {
        t.join().expect("no call panicked");
    }
}
