// NONOS Operating System (AGPL-3.0-or-later)
//! Extraction root for `userland/nonos_allowance/src/rule.rs`. The forwarding
//! function exists because a Charon entry point names a crate-root item; it
//! adds no logic, and the refinement proves it is its function.

#[path = "../../../../../userland/nonos_allowance/src/rule.rs"]
pub mod rule;

pub fn admits(named: bool, spent: u128, amount: u128, limit: u128) -> Result<(), rule::Refusal> {
    rule::admits(named, spent, amount, limit)
}
