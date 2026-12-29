// NONOS Operating System (AGPL-3.0-or-later)
//! How many unmaps of a program the console says, as the kernel decides it:
//! the first few each a line, the rest a count when it ends.

#[path = "../../../../src/syscall/microkernel/memory/accounting/munmap_rule.rs"]
mod munmap_rule;

#[cfg(test)]
mod tests;
