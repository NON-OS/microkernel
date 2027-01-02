// NONOS Operating System (AGPL-3.0-or-later)
//! The x86_64 TLB shootdown protocol, searched over every interleaving of
//! one round with the CPUs it must reach and the APs that come up during it.

#[cfg(test)]
mod arch;
#[cfg(test)]
mod interrupts;
#[cfg(test)]
mod memory;
pub mod model;
#[cfg(test)]
mod process;
pub mod search;
#[cfg(test)]
mod smp;
pub mod switching;
#[cfg(test)]
mod sys;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod walker;
