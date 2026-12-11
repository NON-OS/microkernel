// NONOS Operating System (AGPL-3.0-or-later)
//! Host proofs for the aarch64 switch at the return of an IRQ to EL0. Each reads
//! the source of the kernel and checks the order and settings it keeps.

#[cfg(test)]
mod el0_return_tests;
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
