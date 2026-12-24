// NONOS Operating System (AGPL-3.0-or-later)
//! A page-table space over host memory. Every frame and table is an aligned
//! host allocation named by its host address, so the directmap of the model
//! starts at zero. The model builds tables with its own index arithmetic and
//! the descriptor constructors, never with the walk under proof, and keeps
//! the list of frames that are memory for `covers_ram`.

use crate::arch::paging::descriptor::{self, flags};
use std::alloc::{alloc_zeroed, dealloc, Layout};
use std::cell::RefCell;

pub const PAGE: u64 = 1 << 12;
pub const BLOCK: u64 = 1 << 21;

/// A user page that may be read.
pub const USER_RO: u64 = flags::PRESENT | flags::USER;
/// A user page that may be read and written.
pub const USER_RW: u64 = flags::PRESENT | flags::USER | flags::WRITABLE;
/// A page only the kernel reaches.
pub const KERNEL_RW: u64 = flags::PRESENT | flags::WRITABLE;

type Hook = Box<dyn FnMut(usize)>;

#[derive(Default)]
struct State {
    root: u64,
    allocs: Vec<(u64, Layout)>,
    ram: Vec<(u64, u64)>,
    hook: Option<Hook>,
    serves: usize,
}

std::thread_local! {
    static STATE: RefCell<State> = RefCell::new(State::default());
}

/// The root of the current space, as CR3 would hold it.
pub fn root() -> u64 {
    STATE.with(|s| s.borrow().root)
}

/// Whether `[start, end)` lies inside one frame made as memory.
pub fn covers_ram(start: u64, end: u64) -> bool {
    STATE.with(|s| s.borrow().ram.iter().any(|&(a, b)| a <= start && end <= b))
}

/// The serve point: counts, and runs the hook with the count.
pub fn serve() {
    let (n, hook) = STATE.with(|s| {
        let mut s = s.borrow_mut();
        s.serves += 1;
        (s.serves, s.hook.take())
    });
    if let Some(mut hook) = hook {
        hook(n);
        STATE.with(|s| {
            s.borrow_mut().hook.get_or_insert(hook);
        });
    }
}

/// The current space; its frames and tables go when it drops.
pub struct Space(());

impl Space {
    /// An empty space with its own root, made current.
    pub fn fresh() -> Space {
        STATE.with(|s| *s.borrow_mut() = State::default());
        let root = take(PAGE, false);
        STATE.with(|s| s.borrow_mut().root = root);
        Space(())
    }

    /// Runs `hook(n)` at the n-th serve point from now on.
    pub fn on_serve(&self, hook: impl FnMut(usize) + 'static) {
        STATE.with(|s| {
            let mut s = s.borrow_mut();
            s.serves = 0;
            s.hook = Some(Box::new(hook));
        });
    }

    /// Maps a fresh zeroed frame of `size` (PAGE or BLOCK) at `va` with
    /// `leaf_flags`, through tables that grant user access; `ram` says
    /// whether the frame is memory or a device window. Its host address.
    pub fn map(&self, va: u64, size: u64, leaf_flags: u64, ram: bool) -> u64 {
        let frame = take(size, ram);
        let at = if size == BLOCK {
            slot(down(down(root(), va, 39), va, 30), va, 21)
        } else {
            slot(down(down(down(root(), va, 39), va, 30), va, 21), va, 12)
        };
        let huge = if size == BLOCK { flags::HUGE } else { 0 };
        put(at, descriptor::leaf(frame, leaf_flags | huge));
        frame
    }
}

/// The entry for `va` at `level` (4 is the root's, 1 a page's) in the
/// current space; the tables above it must exist.
pub(crate) fn entry(va: u64, level: u32) -> *mut u64 {
    let mut table = root();
    for l in (level + 1..=4).rev() {
        table = descriptor::address(get(slot(table, va, shift(l))));
    }
    slot(table, va, shift(level))
}

/// Takes the page mapped at `va` out of the current space, as another CPU's
/// unmap would.
pub fn unmap(va: u64) {
    put(entry(va, 1), 0);
}

impl Drop for Space {
    fn drop(&mut self) {
        let allocs = STATE.with(|s| core::mem::take(&mut *s.borrow_mut()).allocs);
        for (at, layout) in allocs {
            // SAFETY: each pair is an allocation `take` made with that layout
            // and freed nowhere else.
            unsafe { dealloc(at as *mut u8, layout) };
        }
    }
}

/// The bytes of a frame, by host address.
pub fn bytes(frame: u64, len: u64) -> &'static mut [u8] {
    // SAFETY: `frame` is a live allocation of the current space at least
    // `len` bytes long, which every caller in this crate passes.
    unsafe { core::slice::from_raw_parts_mut(frame as *mut u8, len as usize) }
}

fn shift(level: u32) -> u32 {
    12 + 9 * (level - 1)
}

fn take(size: u64, ram: bool) -> u64 {
    let layout = Layout::from_size_align(size as usize, size as usize).expect("a power of two");
    // SAFETY: the layout has a non-zero size.
    let at = unsafe { alloc_zeroed(layout) } as u64;
    assert!(at != 0, "the host could not give the model a frame");
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        s.allocs.push((at, layout));
        if ram {
            s.ram.push((at, at + size));
        }
    });
    at
}

fn slot(table: u64, va: u64, shift: u32) -> *mut u64 {
    (table + ((va >> shift) & 0x1FF) * 8) as *mut u64
}

/// The table under the entry for `va` in `table` at `shift`, made if absent.
fn down(table: u64, va: u64, shift: u32) -> u64 {
    let at = slot(table, va, shift);
    if !descriptor::is_present(get(at)) {
        put(at, descriptor::table(take(PAGE, false), true));
    }
    descriptor::address(get(at))
}

fn get(at: *mut u64) -> u64 {
    // SAFETY: `at` is an entry of a table page of the current space.
    unsafe { at.read_volatile() }
}

/// Writes the entry at `at`, which must be an entry of a table of the space.
pub(crate) fn put(at: *mut u64, entry: u64) {
    // SAFETY: `at` is an entry of a table page of the current space, which
    // `take` allocated 4 KiB aligned and keeps alive until the space drops,
    // so the u64 at it is in bounds, aligned and written by this thread alone.
    unsafe { at.write_volatile(entry) }
}

/// The entry at `at`.
#[cfg(test)]
pub(crate) fn read(at: *mut u64) -> u64 {
    get(at)
}
