# NØNOS verification architecture

The sections below say how NØNOS is verified, and what the verification
does and does not establish. It is written for engineers and cryptographers who want to
audit the claims rather than take them on faith. Every property below is checked
by machine on the code in this repository, and every check is reproducible from
a clean checkout.

## The thesis

A proof is only as useful as the distance between the thing proved and the thing
that runs. A kernel that carries a formal model in Lean or Coq has proved
something about the model. Whether the C or Rust that boots on the machine
refines that model is a separate question, and usually an unanswered one. That
gap is where real defects live.

NØNOS is verified on the other side of that gap. The proofs run the actual
`src/` and capsule source, included unmodified through Rust `#[path]`
mechanism, and check it against the properties that matter. Where a property
is naturally stated as an abstract theorem, it is stated in Lean and then shown,
with a second proof over the real code, that the implementation satisfies it. The
model is never left standing on its own.

## Parts

- [The threat model, the four instruments and how the layers connect](ARCHITECTURE-method.md)
- [What is proved for each subsystem, and how](ARCHITECTURE-coverage.md)
- [Reproducing the proofs, and what you must trust](ARCHITECTURE-trust.md)
- [What is not claimed, and findings](ARCHITECTURE-limits.md)
