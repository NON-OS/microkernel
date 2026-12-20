# Lean axioms: kernel declarations

The `lean-axiom` rows of the register (verification/ASSUMPTIONS.md) for
kernel functions and types that Aeneas leaves opaque, most of them bodies that
use inline assembly or raw pointers. Each is an axiom of the extracted modules
named in its row. `tools/nonos-assumptions` reads these pages with the register.

## Parts

- [The architecture declarations: ACPI, port I/O, paging and the ABI](lean-axioms-kernel-arch.md)
- [The other kernel declarations: memory, hardware, drivers, security and the rest](lean-axioms-kernel-other.md)
