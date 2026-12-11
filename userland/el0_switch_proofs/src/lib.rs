// NONOS Operating System (AGPL-3.0-or-later)
//! Host proofs for the aarch64 switch at the return of an IRQ to EL0, read from
//! the source of the kernel for the order and settings it keeps, and the
//! stack pointer a process first enters EL0 with.

#[cfg(test)]
mod el0_return_tests;
#[cfg(test)]
mod entry_stack_tests;
#[cfg(test)]
mod sme_order_tests;
#[cfg(test)]
mod softfloat_tests;
#[cfg(test)]
mod source;
#[cfg(test)]
mod switch_in_tests;
#[cfg(test)]
mod switch_out_tests;
#[cfg(test)]
mod timer_wake_tests;
