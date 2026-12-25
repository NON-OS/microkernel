// NONOS Operating System (AGPL-3.0-or-later)
//! The copies MkProcSpawn takes of its artifacts and the bytes it holds for
//! them (src/syscall/microkernel/capsule_load), as they ship, under a heap
//! that refuses and a process that ends: a copy refused at any point holds
//! nothing, a copy kept for a process its teardown forgets is freed, and a
//! run of random spawn copies on one thread and on eight leaves each heap
//! where it started.

use crate::heap::{live, refusing};
use crate::memory::heap::hold_free;
use crate::model::{bytes, unmap, Space, PAGE, USER_RW};
use crate::process::{be, live as alive};
use crate::syscall::microkernel::capsule_load::{forget, hold, read_blob, Artifact, Kept};
use crate::syscall::microkernel::errnos::{ERRNO_FAULT, ERRNO_INVAL, ERRNO_NOMEM, ERRNO_SRCH};
use std::sync::Mutex;
use std::thread;

const BASE: u64 = 0x40_0000;
/// Pages mapped from BASE: past one piece of 256 KiB.
const PAGES: u64 = 80;
const KINDS: [Artifact; 5] =
    [Artifact::Elf, Artifact::Cert, Artifact::Manifest, Artifact::Trailer, Artifact::Args];

/// The ledger of holds is one for every thread: a test that holds near its
/// bounds runs alone.
static BIG: Mutex<()> = Mutex::new(());

/// A space of PAGES pages, each byte its page number, as process `pid`.
fn space(pid: u32) -> Space {
    be(pid);
    let space = Space::fresh();
    for i in 0..PAGES {
        bytes(space.map(BASE + i * PAGE, PAGE, USER_RW, true), PAGE).fill(i as u8);
    }
    // The shelf is made by the first copy of all, and stays.
    let _ = read_blob(Artifact::Args, BASE, 1);
    space
}

fn user(at: u64, len: usize) -> Vec<u8> {
    (0..len as u64).map(|i| ((at - BASE + i) / PAGE) as u8).collect()
}

#[test]
fn a_copy_refused_by_its_length_or_range_asks_no_heap() {
    let _space = space(41);
    for kind in KINDS {
        let max = kind.max() as u32;
        for (ptr, len, want) in [
            (BASE, 0, ERRNO_INVAL),
            (BASE, max + 1, ERRNO_INVAL),
            (BASE, u32::MAX, ERRNO_INVAL),
            (BASE + PAGES * PAGE, 16, ERRNO_FAULT),
            (BASE + PAGES * PAGE - 8, 16, ERRNO_FAULT),
            (0, 16, ERRNO_FAULT),
            (0xFFFF_8000_0000_0000, 16, ERRNO_FAULT),
        ] {
            let (got, asked) = refusing(|| read_blob(kind, ptr, len).map(drop));
            assert_eq!((got, asked), (Err(want), 0), "{kind:?} ptr {ptr:#x} len {len}");
        }
    }
}

#[test]
fn a_copy_the_heap_cannot_hold_is_enomem_and_holds_nothing() {
    let _space = space(42);
    let start = live();
    let (got, asked) = refusing(|| read_blob(Artifact::Elf, BASE, 4096).map(drop));
    assert_eq!((got, asked), (Err(ERRNO_NOMEM), 1));
    assert_eq!(live(), start);
}

#[test]
fn a_copy_at_its_bound_is_taken_whole() {
    let _alone = BIG.lock().unwrap_or_else(|e| e.into_inner());
    let _space = space(44);
    for kind in [Artifact::Cert, Artifact::Manifest, Artifact::Trailer, Artifact::Args] {
        let max = kind.max();
        let kept =
            read_blob(kind, BASE, max as u32).unwrap_or_else(|e| panic!("{kind:?} at {max}: {e}"));
        assert_eq!(kept.take(), Ok(user(BASE, max)), "{kind:?} at its bound");
    }
}

#[test]
fn an_image_is_copied_whole_across_its_pieces() {
    let _space = space(43);
    let len = (PAGES * PAGE - 300) as usize;
    let kept = read_blob(Artifact::Elf, BASE + 100, len as u32).expect("a mapped image");
    assert_eq!(kept.holds(|b| b.len() == len), Ok(true), "kept while it is read");
    assert_eq!(kept.take(), Ok(user(BASE + 100, len)));
    assert_eq!(Kept::empty().take(), Ok(Vec::new()));
}

#[test]
fn a_range_taken_out_between_pieces_is_efault_and_holds_nothing() {
    let space = space(44);
    let start = live();
    // Page 70 is in the second piece; it goes at the first serve.
    space.on_serve(|_| unmap(BASE + 70 * PAGE));
    let got = read_blob(Artifact::Elf, BASE, (PAGES * PAGE) as u32).map(drop);
    assert_eq!(got, Err(ERRNO_FAULT));
    assert_eq!(live(), start, "the copy of the first piece was freed");
}

#[test]
fn a_copy_for_a_process_that_ended_is_not_kept() {
    let _space = space(45);
    let start = live();
    alive(false);
    let got = read_blob(Artifact::Cert, BASE, 512).map(drop);
    alive(true);
    assert_eq!(got, Err(ERRNO_NOMEM));
    assert_eq!(live(), start);
}

#[test]
fn a_teardown_frees_the_copies_its_process_kept() {
    let _space = space(46);
    let start = live();
    let kept = read_blob(Artifact::Trailer, BASE, 8192).expect("a mapped trailer");
    assert!(live() > start, "the copy is on the shelf");
    forget(46);
    assert_eq!(live(), start, "the teardown freed it");
    assert_eq!(kept.take(), Err(ERRNO_SRCH), "and the spawn finds it gone");
}

#[test]
fn a_hold_is_refused_past_its_bounds_and_given_back_when_dropped() {
    let _big = BIG.lock().unwrap_or_else(|e| e.into_inner());
    be(47);
    let all = [(Artifact::Elf, Artifact::Elf.max() as u32)];
    hold_free(1 << 20);
    assert!(hold(&all).is_err(), "too little heap left past the floor");
    hold_free(1 << 30);
    let first = hold(&all).expect("one image's worth");
    let images = [(Artifact::Elf, Artifact::Elf.max() as u32), (Artifact::Cert, 65_536)];
    assert!(hold(&images).is_err(), "past the share of the process");
    drop(first);
    assert!(hold(&images).is_ok(), "the share is given back on the drop");
    let again = hold(&all).expect("held");
    forget(47);
    assert!(hold(&images).is_ok(), "a teardown gives the share back");
    drop(again);
}

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
}

/// Random spawn copies as process `pid`: each answers a copy or a defined
/// refusal, and the heap of the thread comes back after each.
fn run(pid: u32, seed: u64) {
    let _space = space(pid);
    let mut rng = Rng(seed | 1);
    let start = live();
    for _ in 0..1500 {
        let kind = KINDS[(rng.next() % 5) as usize];
        let len = match rng.next() % 5 {
            0 => 0,
            1 => kind.max() as u32 + (rng.next() % 3) as u32,
            2 => u32::MAX,
            _ => 1 + (rng.next() % (PAGES * PAGE + 64)) as u32,
        };
        let ptr = BASE + rng.next() % (PAGES * PAGE + 64);
        let held = hold(&[(kind, len)]);
        let refuse = rng.next().is_multiple_of(4);
        let end = rng.next().is_multiple_of(6);
        if end {
            alive(false);
        }
        let got = if refuse {
            refusing(|| read_blob(kind, ptr, len)).0
        } else {
            read_blob(kind, ptr, len)
        };
        alive(true);
        match got {
            Ok(kept) => match rng.next() % 3 {
                0 => {
                    let b = kept.take().expect("kept");
                    assert_eq!(b, user(ptr, len as usize), "{kind:?} at {ptr:#x}");
                }
                1 => forget(pid),
                _ => drop(kept),
            },
            Err(e) => assert!([ERRNO_INVAL, ERRNO_FAULT, ERRNO_NOMEM].contains(&e), "{e}"),
        }
        drop(held);
        assert_eq!(live(), start, "a spawn copy left bytes on the heap of the thread");
    }
    forget(pid);
}

#[test]
fn random_spawn_copies_on_one_thread_hold_nothing_after() {
    let _big = BIG.lock().unwrap_or_else(|e| e.into_inner());
    run(60, 0x9E37_79B9_7F4A_7C15);
}

#[test]
fn random_spawn_copies_on_eight_threads_hold_nothing_after() {
    let _big = BIG.lock().unwrap_or_else(|e| e.into_inner());
    let threads: Vec<_> = (0..8u32)
        .map(|t| thread::spawn(move || run(70 + t, 0xD1B5_4A32_D192_ED03 ^ (u64::from(t) << 32))))
        .collect();
    for t in threads {
        t.join().expect("no copy panicked");
    }
}
