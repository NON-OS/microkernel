// NONOS Operating System (AGPL-3.0-or-later)
//! An aarch64 CPU as `early_walk` of the kernel sees it: the walker, the
//! barrier, PAR_EL1, the clock and the CPU number, and a list of what was asked.

use std::cell::{Cell, RefCell};
use std::sync::atomic::{AtomicUsize, Ordering};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Asked {
    Barrier,
    Read(u64),
    Write(u64),
    UserRead(u64),
    UserWrite(u64),
}

/// What the walker finds at every address.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Page {
    Absent,
    /// There, and not for EL0.
    Closed,
    ReadOnly,
    Writable,
}

/// CPUs below this are for a test to name; each thread starts on one above.
pub const NAMED: usize = 8;
static NEXT: AtomicUsize = AtomicUsize::new(NAMED);

thread_local! {
    pub static ASKED: RefCell<Vec<Asked>> = const { RefCell::new(Vec::new()) };
    pub static PAGE: Cell<Page> = const { Cell::new(Page::Writable) };
    /// PAR_EL1: a walk leaves the address it was asked for here.
    pub static PAR: Cell<u64> = const { Cell::new(0) };
    pub static NOW_US: Cell<u64> = const { Cell::new(1) };
    pub static CPU: Cell<usize> = Cell::new(NEXT.fetch_add(1, Ordering::Relaxed));
}

pub fn asked() -> Vec<Asked> {
    ASKED.take()
}

fn ask(what: Asked) {
    ASKED.with_borrow_mut(|a| a.push(what));
}

pub mod mmu {
    pub const KERNEL_SPACE_START: u64 = 0xFFFF_8000_0000_0000;

    pub mod translation {
        use super::super::{ask, Asked, Page, PAGE, PAR};

        pub fn read_par() -> u64 {
            PAR.get()
        }

        pub fn write_par(par: u64) {
            PAR.set(par);
        }

        pub struct TranslationFault(Page);

        impl TranslationFault {
            pub fn is_permission_fault(&self) -> bool {
                self.0 != Page::Absent
            }
        }

        fn walk(va: u64, good: &[Page]) -> Result<u64, TranslationFault> {
            good.contains(&PAGE.get()).then_some(va).ok_or(TranslationFault(PAGE.get()))
        }

        pub fn translate_stage1_read(va: u64) -> Result<u64, TranslationFault> {
            ask(Asked::Read(va));
            PAR.set(va);
            walk(va, &[Page::Closed, Page::ReadOnly, Page::Writable])
        }

        pub fn translate_stage1_write(va: u64) -> Result<u64, TranslationFault> {
            ask(Asked::Write(va));
            PAR.set(va);
            walk(va, &[Page::Writable])
        }

        pub fn translate_user_read(va: u64) -> Result<u64, TranslationFault> {
            ask(Asked::UserRead(va));
            PAR.set(va);
            walk(va, &[Page::ReadOnly, Page::Writable])
        }

        pub fn translate_user_write(va: u64) -> Result<u64, TranslationFault> {
            ask(Asked::UserWrite(va));
            PAR.set(va);
            walk(va, &[Page::Writable])
        }
    }
}

pub mod cpu {
    pub fn cpu_id() -> usize {
        super::CPU.get()
    }

    pub mod id {
        pub use super::cpu_id;
    }

    pub fn instruction_barrier() {
        super::ask(super::Asked::Barrier);
    }
}

pub mod timer {
    pub fn current_time_us() -> u64 {
        super::NOW_US.get()
    }

    pub fn set_timer(_ns: u64) {}
}
