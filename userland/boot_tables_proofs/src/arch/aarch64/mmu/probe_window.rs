// NONOS Operating System (AGPL-3.0-or-later)
//! What a test may ask of the stack window and of the level 1 tables past
//! the first 512 GiB, beside `probe`.

use super::l1_span::{existing_l2_for, Half};
use super::stack_window;

pub use stack_window::{cpu_stack_top, in_window, STACK_SLOT, STACK_WINDOW};

/// Whether the boot tables hung the stack window off level 0.
pub fn window_built() -> bool {
    stack_window::built()
}

/// The window's level 2 entries that hold a table: the CPU stacks' level 3
/// tables, which the boot tables install and nothing else.
pub fn window_tables() -> usize {
    // SAFETY: the tables are only read, after `probe::build` wrote them.
    let l2 = unsafe { stack_window::l2() };
    (0..512).filter(|index| l2.is_table(*index)).count()
}

/// The level 3 tables the CPU stacks take, by the kernel's count.
pub const CPU_L3_TABLES: usize = stack_window::CPU_L3_TABLES;

/// Whether the gigabyte holding `pa` has a level 2 table in the identity map
/// (`direct` false) or the direct map (`direct` true).
pub fn has_l2(pa: u64, direct: bool) -> bool {
    let half = if direct { Half::Direct } else { Half::Identity };
    // SAFETY: the tables are only read, after `probe::build` wrote them.
    unsafe { existing_l2_for(pa, half) }.is_some()
}
