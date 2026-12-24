// NONOS Operating System (AGPL-3.0-or-later)
//! Eight threads: four callers, each in its own address space, and four
//! writers, each flipping the user pages of one caller word by word between
//! two patterns for as long as the calls run, as another thread of the
//! program would. Every reader a system call takes its arguments through
//! (copy_from_user, read_user_value, read_user_bytes, and the crypto calls'
//! read_array and read_vec) answers a kernel copy: each byte one the writer
//! stored, read once, and the copy does not move after the call returns
//! however the user bytes go on changing. A length checked in that copy is
//! the length used, so no check is made on one value and acted on with
//! another.

use crate::model::{bytes, Space, PAGE, USER_RW};
use crate::syscall::dispatch::crypto::{read_array32, read_vec, write};
use crate::usercopy::{copy_from_user, read_user_bytes, read_user_value};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::thread;

const A: u64 = 0x1111_1111_1111_1111;
const B: u64 = 0x2222_2222_2222_2222;
const PAGES: u64 = 3;
const BASE: u64 = 0x40_0000;
const CALLERS: usize = 4;
const ROUNDS: usize = 3000;

/// A byte a writer may have stored.
fn stored(b: u8) -> bool {
    b == 0x11 || b == 0x22
}

/// Flips every word of the `PAGES` frames at `frames` between A and B until
/// `stop`, each word stored whole. The frames are the caller's own memory.
fn writer(frames: Vec<u64>, stop: Arc<AtomicBool>) -> thread::JoinHandle<u64> {
    thread::spawn(move || {
        let mut round = 0u64;
        while !stop.load(Ordering::Relaxed) {
            for &f in &frames {
                for w in 0..PAGE / 8 {
                    // SAFETY: `f` is a live 4 KiB frame of the caller's space,
                    // which the caller keeps until it has stopped this writer,
                    // and `w * 8` is an aligned word inside it.
                    let word = unsafe { &*((f + w * 8) as *const AtomicU64) };
                    word.store(
                        if (round + w).is_multiple_of(2) { A } else { B },
                        Ordering::Relaxed,
                    );
                }
            }
            round += 1;
        }
        round
    })
}

/// A copy the call holds: every byte one a writer stored, and the same bytes
/// a moment later, while the writer goes on.
fn held(copy: &[u8]) {
    assert!(copy.iter().all(|&b| stored(b)), "a byte no writer stored");
    let first = copy.to_vec();
    thread::yield_now();
    assert_eq!(copy, &first[..], "the copy moved after the call returned");
}

/// The handler shape: a record of a length word and a body, copied once; the
/// length checked in the copy, then used on the copy.
fn record(rec: &[u8; 32]) -> usize {
    let len = (rec[0] as usize) % 64;
    if len > rec.len() - 1 {
        return 0;
    }
    rec[1..=len].len()
}

fn caller(seed: u64) {
    let space = Space::fresh();
    let frames: Vec<u64> =
        (0..PAGES).map(|i| space.map(BASE + i * PAGE, PAGE, USER_RW, true)).collect();
    for &f in &frames {
        bytes(f, PAGE).fill(0x11);
    }
    let stop = Arc::new(AtomicBool::new(false));
    let flips = writer(frames.clone(), Arc::clone(&stop));
    let mut x = seed | 1;
    let mut next = |n: u64| {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        x % n
    };
    for _ in 0..ROUNDS {
        let at = BASE + next(PAGES * PAGE - 64);
        let len = 1 + next(2 * PAGE) as usize;
        let len = len.min((BASE + PAGES * PAGE - at) as usize);

        let mut buf = vec![0u8; len];
        copy_from_user(at, &mut buf).expect("a mapped range reads");
        held(&buf);

        let v = read_user_bytes(at, len).expect("a mapped range reads");
        assert_eq!(v.len(), len);
        held(&v);

        let word = read_user_value::<u64>(at & !7).expect("an aligned word reads");
        held(&word.to_le_bytes());
        // A word stored whole and read by a typed read of its own size is read
        // whole: the value is one the writer stored.
        assert!(word == A || word == B, "a torn word {word:#x}");

        for got in read_array32(at) {
            let rec = got.expect("32 mapped bytes read");
            held(&rec);
            let n = record(&rec);
            assert!(n < 32);
        }
        let max = 2 * PAGE as usize;
        for got in read_vec(at, len as u64, max) {
            let v = got.expect("a mapped range reads");
            assert_eq!(v.len(), len);
            held(&v);
        }
        if len > max {
            assert!(read_vec(at, len as u64, max).iter().all(|r| *r == Err(-22)));
        }
    }
    // The writers of results write whole: every byte of the range is the
    // result, read back once the flips stop.
    stop.store(true, Ordering::Relaxed);
    assert!(flips.join().expect("the writer ends") > 0, "the writer never ran");
    let out = [0x5Au8; 48];
    assert_eq!(write(BASE + 100, &out), [48, 48]);
    let mut back = [0u8; 48];
    copy_from_user(BASE + 100, &mut back).expect("reads back");
    assert_eq!(back, out);
}

#[test]
fn eight_threads_race_every_argument_reader_and_each_reads_once() {
    let callers: Vec<_> =
        (0..CALLERS as u64).map(|i| thread::spawn(move || caller(0x9E37_79B9 + i))).collect();
    for c in callers {
        c.join().expect("a caller ran every read to the end");
    }
}
