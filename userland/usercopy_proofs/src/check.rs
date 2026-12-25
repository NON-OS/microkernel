// NONOS Operating System (AGPL-3.0-or-later)
//! The properties, drawn from any bytes so a host test and a fuzz target ask
//! the same questions.
//!
//! `paths` lays out a window of user pages, each absent, readable, writable,
//! the kernel's alone or a device window, and asks every copy path for a
//! range anywhere near it, at the top of user space, in the kernel half or
//! wrapping: each answer is the one an independent reading of the policy and
//! the page states gives, an accepted copy moves exactly the range, and a
//! refused one moves no byte either way.
//!
//! `unmapped` takes one page out at a serve point of a copy already under
//! way, as another CPU's unmap would: no byte reaches the frame after it
//! left, a refused copy has moved a prefix and nothing else, and a reader
//! that answers at all answers with every byte it was asked for.
//!
//! `data_calls` (data.rs) makes the user object calls, MkDataFeed, the crypto
//! vector readers, the artifact copies of MkProcSpawn and local_image's copy
//! and digest over the same windows; `crypto_calls` (crypto.rs) the crypto
//! calls themselves, over a window and a capsule's answer.

mod crypto;
mod data;

pub use crypto::crypto_calls;
pub use data::data_calls;

use crate::model::{bytes, unmap, Space, KERNEL_RW, PAGE, USER_RO, USER_RW};
use crate::smp::SERVE_UNIT;
use crate::usercopy::{
    copy_from_user, copy_to_user, read_user_bytes, read_user_value, take_buffer,
    validate_user_read, validate_user_write, UsercopyError,
};
use std::cell::Cell;
use std::rc::Rc;

/// The top of user space and the most one copy takes, as policy.rs has them.
pub const USER_END: u64 = 0x0000_7FFF_FFFF_FFFF;
pub const MOST: usize = 64 * 1024 * 1024;

/// Bytes read in order, zero once they run out.
pub struct Draw<'a>(pub &'a [u8]);

impl Draw<'_> {
    pub fn byte(&mut self) -> u8 {
        let (first, rest) = self.0.split_first().map_or((0, &[][..]), |(f, r)| (*f, r));
        self.0 = rest;
        first
    }

    pub fn word(&mut self) -> u64 {
        (0..8).fold(0, |w, _| w << 8 | u64::from(self.byte()))
    }

    pub fn below(&mut self, n: u64) -> u64 {
        self.word() % n.max(1)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Page {
    Absent,
    Read,
    Write,
    Kernel,
    Device,
}

const WINDOW: u64 = 8;

/// One page of the window: its state and, when mapped, its frame.
struct Laid {
    va: u64,
    state: Page,
    frame: u64,
}

/// The state of the page holding `va`: its window entry, else absent.
fn state_at(laid: &[Laid], va: u64) -> Page {
    laid.iter().find(|p| p.va == va & !(PAGE - 1)).map_or(Page::Absent, |p| p.state)
}

/// What the policy and the page states say a copy of `len` at `addr` gets.
pub fn expected(
    states: impl Fn(u64) -> Page,
    addr: u64,
    len: usize,
    write: bool,
) -> Result<(), UsercopyError> {
    if addr == 0 {
        return Err(UsercopyError::NullPointer);
    }
    if len > MOST {
        return Err(UsercopyError::SizeTooLarge);
    }
    if len == 0 {
        return Ok(());
    }
    let end = addr.checked_add(len as u64 - 1).ok_or(UsercopyError::AddressOverflow)?;
    if end > USER_END {
        return Err(UsercopyError::InvalidAddress);
    }
    let mut page = addr & !(PAGE - 1);
    while page <= end {
        match states(page) {
            Page::Absent => return Err(UsercopyError::PageNotMapped),
            Page::Device => return Err(UsercopyError::NotMemory),
            Page::Kernel => return Err(UsercopyError::PageNotUser),
            Page::Read if write => return Err(UsercopyError::PageNotWritable),
            Page::Read | Page::Write => {}
        }
        page += PAGE;
    }
    Ok(())
}

/// Every byte of the window, page by page, as its frames hold them.
fn snapshot(laid: &[Laid]) -> Vec<Vec<u8>> {
    laid.iter()
        .map(|p| if p.frame == 0 { Vec::new() } else { bytes(p.frame, PAGE).to_vec() })
        .collect()
}

/// The byte at `va` as the frames hold it, if the window maps it.
fn at(laid: &[Laid], va: u64) -> Option<u8> {
    let p = laid.iter().find(|p| p.va == va & !(PAGE - 1) && p.frame != 0)?;
    Some(bytes(p.frame, PAGE)[(va & (PAGE - 1)) as usize])
}

/// Lays the window at `base` from `d`, filling every frame with drawn bytes.
fn lay(space: &Space, base: u64, d: &mut Draw) -> Vec<Laid> {
    (0..WINDOW)
        .map(|i| {
            let va = base + i * PAGE;
            let state = match d.below(5) {
                0 => Page::Absent,
                1 => Page::Read,
                2 => Page::Write,
                3 => Page::Kernel,
                _ => Page::Device,
            };
            let frame = match state {
                Page::Absent => 0,
                Page::Read => space.map(va, PAGE, USER_RO, true),
                Page::Write => space.map(va, PAGE, USER_RW, true),
                Page::Kernel => space.map(va, PAGE, KERNEL_RW, true),
                Page::Device => space.map(va, PAGE, USER_RW, false),
            };
            if frame != 0 {
                bytes(frame, PAGE).iter_mut().for_each(|b| *b = d.byte());
            }
            Laid { va, state, frame }
        })
        .collect()
}

/// A start anywhere near the window, at the top of user space, in the
/// kernel half, or one that wraps.
fn start(base: u64, d: &mut Draw) -> u64 {
    match d.below(8) {
        0 => u64::MAX - d.below(2 * PAGE),
        1 => 0xFFFF_8000_0000_0000 + d.below(4 * PAGE),
        2 => USER_END + 1 - d.below(2 * PAGE),
        3 => 0,
        _ => base.wrapping_sub(PAGE).wrapping_add(d.below((WINDOW + 2) * PAGE)),
    }
}

fn length(d: &mut Draw) -> usize {
    match d.below(16) {
        0 => MOST + 1 + d.below(PAGE) as usize,
        1 => usize::MAX - d.below(PAGE) as usize,
        2 => 0,
        _ => d.below(3 * PAGE) as usize,
    }
}

/// One drawn window and ranges on it, through every path.
pub fn paths(data: &[u8]) {
    let mut d = Draw(data);
    let space = Space::fresh();
    let base = match d.below(3) {
        0 => 0x40_0000,
        1 => (USER_END + 1) - WINDOW * PAGE,
        _ => 0,
    };
    let laid = lay(&space, base, &mut d);
    for _ in 0..4 {
        let addr = start(base, &mut d);
        let mut len = length(&mut d);
        // Now and then a range that ends on the top of user space, or one
        // byte past it.
        if addr <= USER_END && USER_END - addr < 3 * PAGE && d.below(2) == 0 {
            len = (USER_END - addr + 1 + d.below(2)) as usize;
        }
        let states = |va| state_at(&laid, va);
        let want_read = expected(states, addr, len, false);
        let want_write = expected(states, addr, len, true);
        assert_eq!(validate_user_read(addr, len), want_read, "{addr:#x}+{len}");
        assert_eq!(validate_user_write(addr, len), want_write, "{addr:#x}+{len}");
        if len > 3 * PAGE as usize {
            assert!(want_read.is_err());
            // The buffer a reader lands in is taken fallibly: a length no
            // heap holds is refused, not a halt.
            if len > isize::MAX as usize {
                assert_eq!(take_buffer(len).map(|_| ()), Err(UsercopyError::SizeTooLarge));
            }
            continue;
        }
        let before = snapshot(&laid);
        let mut dst = vec![0xA5u8; len];
        let got = copy_from_user(addr, &mut dst);
        assert_eq!(got, want_read, "read {addr:#x}+{len}");
        assert_eq!(snapshot(&laid), before, "a read changed user memory");
        for (i, b) in dst.iter().enumerate() {
            let want = if got.is_ok() {
                at(&laid, addr + i as u64).expect("an accepted byte is mapped")
            } else {
                0xA5
            };
            assert_eq!(*b, want, "byte {i} of a read of {addr:#x}+{len}");
        }
        assert_eq!(read_user_bytes(addr, len).as_deref().map_err(|e| *e), got.map(|()| &dst[..]));
        let src: Vec<u8> = (0..len).map(|_| d.byte()).collect();
        let got = copy_to_user(addr, &src);
        assert_eq!(got, want_write, "write {addr:#x}+{len}");
        for (p, was) in laid.iter().zip(&before).filter(|(p, _)| p.frame != 0) {
            for (o, b) in was.iter().enumerate() {
                let va = p.va + o as u64;
                let inside = got.is_ok() && va.wrapping_sub(addr) < len as u64;
                let want = if inside { src[(va - addr) as usize] } else { *b };
                assert_eq!(
                    bytes(p.frame, PAGE)[o],
                    want,
                    "byte {va:#x} after a write of {addr:#x}+{len}"
                );
            }
        }
        assert_value(&laid, addr, &mut d);
    }
}

/// The typed reader: a value only when its every byte is mapped user memory,
/// and then exactly those bytes; refused when misaligned for its type.
fn assert_value(laid: &[Laid], addr: u64, d: &mut Draw) {
    let states = |va| state_at(laid, va);
    let got = read_user_value::<[u8; 8]>(addr);
    match expected(states, addr, 8, false) {
        Ok(()) => {
            let want: Vec<u8> = (0..8).map(|i| at(laid, addr + i).expect("mapped")).collect();
            assert_eq!(got.expect("an accepted value").as_slice(), &want[..]);
        }
        Err(e) => assert_eq!(got, Err(e)),
    }
    let word = addr.wrapping_add(d.below(8));
    let got = read_user_value::<u64>(word);
    let want = if !word.is_multiple_of(8) {
        Err(UsercopyError::MisalignedAddress)
    } else {
        expected(states, word, 8, false)
    };
    assert_eq!(got.map(|_| ()), want, "a u64 at {word:#x}");
}

/// A copy of drawn length over a run of writable pages, one of which another
/// CPU unmaps at a drawn serve point.
pub fn unmapped(data: &[u8]) {
    let mut d = Draw(data);
    let space = Space::fresh();
    let pages = 24;
    let base = 0x80_0000;
    let frames: Vec<u64> =
        (0..pages).map(|i| space.map(base + i * PAGE, PAGE, USER_RW, true)).collect();
    for &f in &frames {
        bytes(f, PAGE).iter_mut().for_each(|b| *b = d.byte());
    }
    let mut victim = d.below(pages);
    let mut when = 1 + d.below(48) as usize;
    let addr = base + d.below(PAGE * 2);
    let len = (d.below((pages - 2) * PAGE) + 1) as usize;
    let mode = d.below(3);
    // Half the runs aim at the hard one: the page a byte copy is on when it
    // first stops to serve, taken out at that serve. A copy validates each
    // page of its range at a serve of its own, then serves once a unit.
    // It moves to the end of its first page, then page by page, and stops at
    // the first page boundary a unit or more in.
    let mut first_stop = PAGE - addr % PAGE;
    while first_stop < SERVE_UNIT as u64 {
        first_stop += PAGE;
    }
    if mode < 2 && (len as u64) > first_stop && d.below(2) == 0 {
        let pages_in_range = (addr + len as u64 - 1) / PAGE - addr / PAGE + 1;
        victim = (addr + first_stop - base) / PAGE;
        when = pages_in_range as usize + 1;
    }
    let gone: Rc<Cell<Option<Vec<u8>>>> = Rc::new(Cell::new(None));
    let (g, f) = (Rc::clone(&gone), frames[victim as usize]);
    space.on_serve(move |n| {
        if n == when {
            unmap(base + victim * PAGE);
            g.set(Some(bytes(f, PAGE).to_vec()));
        }
    });
    let user = |va: u64| bytes(frames[((va - base) / PAGE) as usize], PAGE)[(va % PAGE) as usize];
    let before: Vec<u8> = (0..pages * PAGE).map(|o| user(base + o)).collect();
    let src: Vec<u8> = (0..len).map(|_| d.byte()).collect();
    let mut dst = vec![0xA5u8; len];
    let got = match mode {
        0 => copy_to_user(addr, &src),
        1 => copy_from_user(addr, &mut dst),
        _ => match read_user_bytes(addr, len) {
            Ok(v) => {
                assert_eq!(v.len(), len, "a reader answers with every byte or none");
                dst.copy_from_slice(&v);
                Ok(())
            }
            Err(e) => Err(e),
        },
    };
    let left = gone.take();
    if let Some(at_unmap) = &left {
        assert_eq!(
            &bytes(frames[victim as usize], PAGE)[..],
            &at_unmap[..],
            "a byte reached a frame after its unmap"
        );
    }
    if let Err(e) = got {
        assert_eq!(e, UsercopyError::PageNotMapped);
        assert!(left.is_some(), "refused with every page mapped");
    }
    let range = |va: u64| va >= addr && va - addr < len as u64;
    let after: Vec<u8> = (0..pages * PAGE).map(|o| user(base + o)).collect();
    match mode {
        0 => {
            let moved =
                (0..len).take_while(|&i| after[(addr - base) as usize + i] == src[i]).count();
            for o in 0..pages * PAGE {
                let va = base + o;
                let i = va.wrapping_sub(addr) as usize;
                let want = if range(va) && i < moved { src[i] } else { before[o as usize] };
                assert_eq!(after[o as usize], want, "byte {va:#x} of a write of {addr:#x}+{len}");
            }
            assert!(got.is_err() || moved == len, "accepted with bytes not moved");
        }
        _ => {
            assert_eq!(after, before, "a read changed user memory");
            let at_from = |i: usize| before[(addr - base) as usize + i];
            let moved = (0..len).take_while(|&i| dst[i] == at_from(i)).count();
            assert!(
                dst[moved..].iter().all(|&b| b == 0xA5),
                "a read left bytes that are not the caller's"
            );
            assert!(got.is_err() || moved == len, "accepted with bytes not read");
            if mode == 2 && got.is_err() {
                // A refused reader hands back no buffer at all.
                assert!(dst.iter().all(|&b| b == 0xA5));
            }
        }
    }
}
