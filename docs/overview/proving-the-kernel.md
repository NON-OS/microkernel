# Proving the NØNOS kernel core in Lean

eKisNonos, 2 November 2026

What NØNOS proves about its kernel in Lean 4 is set out here, with how the
proofs are tied to the Rust that ships, what the work found in the kernel, and
what it does not cover. It is written for someone who wants to check the claims,
so every statement names the file, the theorem or the test it comes from.

## Parts

- [What NØNOS is, and the checks that existed before](proving-the-kernel-background.md)
- [The model, and the tables read from the code](proving-the-kernel-model.md)
- [The properties and what they found](proving-the-kernel-properties.md): the five properties, the three faults the proofs found in the kernel, and the further properties.
- [From the model to the code](proving-the-kernel-code.md): how the corpus grows, how the model is held to the Rust it describes, what the model leaves out, how to reproduce every result, and the work in numbers.
