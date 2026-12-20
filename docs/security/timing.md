# Timing channels and WCET

Status for 0.9.4 (M9 in the [formal roadmap](../roadmap/formal.md)): **not
proved**. No theorem bounds how long a call takes or shows that a secret
cannot be read from timing. What is proved, what the kernel does without a
proof, and what is not done are below.

## What is proved

| Claim | Theorems | What it does not cover |
|---|---|---|
| The constant-time comparison, selection, zero test and leading-zero count compute the right value | `CtRefinement.lean`, `CtEqRefinement.lean`, `CtCompareRefinement.lean`, `CtPrimitivesRefinement.lean`, `CtSelectClzRefinement.lean`, `ConstantTimeSelectRefinement.lean` in [verification/extraction](../../verification/extraction/lean/NonosExtraction/CtRefinement.lean) | the time they take: there is no cost or leakage model of the compiled code, so "constant time" is the intent of the code, checked for value only |
| The table-free AES S-box equals the kernel S-box table | [`ConstantTimeAesRefinement.lean`](../../verification/extraction/lean/NonosExtraction/ConstantTimeAesRefinement.lean) | that it leaks no index through the cache; it has no table, which is the reason it exists, but that is not a theorem |
| A context switch takes the indirect branch prediction barrier exactly when the process changes on a CPU with IBPB; kernel entry rewrites SPEC_CTRL exactly with IBRS and without enhanced IBRS | [`SpectrePolicyRefinement.lean`](../../verification/extraction/lean/NonosExtraction/SpectrePolicyRefinement.lean), over the extracted [`policy.rs`](../../src/security/hardening/spectre_mitigations/policy.rs#L51 "barrier_on_switch") | the MSR writes that act on the decision, which are inline assembly, and whether the barrier is enough on a given CPU |

## What the kernel does, with no proof

On x86_64:

- A context switch to another process runs IBPB and refills the return stack
  buffer ([`switch.rs:33`](../../src/security/hardening/spectre_mitigations/switch.rs#L33 "switch_barrier"),
  called from [`dispatch.rs:41`](../../src/arch/x86_64/context/switch/dispatch.rs#L41 "switch_barrier")).
- Every entry from user code, by system call, trap or interrupt, refills the
  return stack buffer and, where the policy above says so, rewrites
  SPEC_CTRL ([`hooks.rs:25`](../../src/security/hardening/spectre_mitigations/hooks.rs#L25 "kernel_entry_mitigations")).
- Every return to user code runs VERW on a CPU that reports MD_CLEAR, so the
  CPU buffers do not carry kernel data out
  ([`verw.inc:31`](../../src/arch/x86_64/asm/verw.inc#L31 "verw"),
  [`hooks.rs:31`](../../src/security/hardening/spectre_mitigations/hooks.rs#L31 "kernel_exit_mitigations")).
- An L1D flush is written ([`l1d.rs:25`](../../src/security/hardening/spectre_mitigations/l1d.rs#L25 "l1d_flush"))
  but no transition calls it.

On aarch64, every entry from EL0 runs the mitigations each CPU needs in the
vectors, before any indirect branch, and SSBD is set at boot where the
decision for the CPU calls for it
([`spectre.rs`](../../src/arch/aarch64/security/spectre.rs)). No context switch
on aarch64 takes a barrier between processes.

## What is not done

- **WCET.** No call has a bound on its steps or its time. A step bound over
  the extracted code is possible; a time bound needs a timing model of the
  CPU, which vendors do not publish.
- **Time protection.** There is no cache partitioning or colouring and no
  flush of shared microarchitectural state between capsules. A capsule that
  shares a core or a cache with another may observe its memory access
  pattern.
- **Measurement.** No statistical timing test of the constant-time code runs
  in CI.

The [M9 plan](../roadmap/formal-depth-trust-path.md#m9-timing-channels-and-wcet) gives
the order: step bounds after the whole-core refinement, then time protection
following the hardware and software contract approach.
