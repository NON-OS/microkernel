# Lean axioms: library declarations

The `lean-axiom` rows of the register (verification/ASSUMPTIONS.md) for
declarations of Rust standard library and third-party crates that Aeneas
leaves opaque. Each is an axiom of the extracted modules named in its row, so
no theorem resting on it has a standard axiom closure. `tools/nonos-assumptions`
reads these pages with the register.

## Parts

- [The `core` declarations](lean-axioms-library-core.md)
- [The `alloc`, `blake3`, `heapless` and `spin` declarations, and instances on primitive types](lean-axioms-library-crates.md)
