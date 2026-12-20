# Current state, measured

This is what `src/` holds, according to the code: for each top-level module and each subtree over about 1,000 lines, what it does, its size, the privileged operation it actually needs, and who calls it. [method.md](method.md) gives the scripts. The outcome classes (K, R, U, D, X) are argued in [04-classification.md](04-classification.md); they appear here only so the table can be read once.

## Parts

- [Totals, the per-module table and how the kernel is entered](01-current-state-totals.md)
- [The modules arch, hardware, memory, process and security](01-current-state-large-modules.md)
- [The modules crypto, userspace, syscall, fs, elf, kernel_core and the smaller ones](01-current-state-other-modules.md)
- [The trust chain into the kernel, and what surprised](01-current-state-findings.md)
