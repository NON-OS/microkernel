# Formal verification: cryptography, binaries and timing (M7 to M9)

The milestones on cryptography of the trust path, binary-level assurance, and timing channels.

## M7. Cryptography on the trust path

**Ed25519.** `ed25519_verify_correct`: the extracted Rust verify equals RFC 8032 verify over the field and group defined in Lean. `verification/lean` has the field (`ed_field`), not the curve law.

**ML-DSA-65 (FIPS 204).** It is C (pqclean, about 2,500 lines plus 1,094 lines of FIPS 202), so it is unextractable. Two options:

- Port it to Rust and extract it.
- Leave ring 0 in phase 4 as the plan says, and prove the userland verifier instead.

**Constant time.** `ct_verify`: the extracted functions' control flow and memory addresses do not depend on secret inputs. This is a Lean information-flow type over the Aeneas output. Verification of a public signature has few secrets; the obligation applies to the signing and key handling that stay in the TCB.

Size: 3 to 5 person-years. Comparable work exists (HACL*, libcrux), but none is in Lean on this code.

## M8. Binary-level assurance

Option A: translation validation of rustc/LLVM output for the core object code against the Aeneas-extracted semantics. This needs a Lean x86-64 (and AArch64) ISA model and a per-function symbolic equivalence. It is about 3 to 5 person-years and the riskiest milestone.

Option B, which is honest and cheap: state the assumption precisely in `ASSUMPTIONS.md` and pin the toolchain hash in the corpus root:

- The MIR semantics of Aeneas/Charon match those of rustc.
- rustc and LLVM preserve the MIR semantics for this target and these flags.
- Inline assembly (entry, context switch, about 600 lines across arches) is correct.

Recommendation: do Option B now and Option A after M2.

## M9. Timing channels and WCET

WCET:

- A loop-bound theorem for every core call: `step_bounded`, each call executes at most N extracted Lean steps. This is a bound on the program, not on time.
- A hardware timing bound needs a timing model the vendors don't publish. State it as such.

Time protection (cache colouring, flush-on-domain-switch) is research. No verified kernel has proved it. Target the Sison et al. hardware-software contract approach.

Size: 2 to 4 person-years. Status should be published as "not proved" until it is.
