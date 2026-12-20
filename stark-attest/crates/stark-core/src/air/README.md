# The AIR engine and the monolithic FRI verifier

This module is the algebraic intermediate representation (AIR) a STARK proves,
and the machinery built on top of it that fuses a whole FRI verification into a
single constant-size proof.

## Parts

- [The AIR trait, and why a monolith](docs/design.md)
- [The trace layout, what is proven and wired, and how to reproduce it](docs/trace.md)
