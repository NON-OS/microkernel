// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel files that decide what a page-table change owes, mounted as
//! they stand, over one page table and a TLB that writes down what it is
//! asked.

pub mod addr;
pub mod paging;
