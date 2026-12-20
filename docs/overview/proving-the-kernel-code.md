# Proving the NØNOS kernel core: from the model to the code

The third part of [Proving the NØNOS kernel core in Lean](proving-the-kernel.md).

## Growing the corpus

The same work added to the two older trees.

`verification/lean` gained nine modules, each about code that had no Lean
model:

- `GrantEnvelope`, the grant rule and its envelope. It proves that no
  sequence of passing grants takes a process past its envelope and keeps the
  counterexample to the old rule as a theorem.
- `SecretLog`, the spawn rule that withholds Debug from a holder of keys,
  input or a device secret. It removes Debug and nothing else, and only from
  such a holder.
- `ProfileTrim`, the boot profile trim. No capsule keeps Network on an
  offline boot, and the secret bits pass through untouched.
- `ImageCeilingGate`, the image ceiling gate. It admits a request exactly
  when nothing is over the ceiling, and names only forbidden bits.
- `AllowlistBits`, its allowlist bitmaps. The derived list answers
  exactly what the capability tables answered, for every slot and both
  launcher answers.
- `ShareRights`, the surface share rights. Teardown and release drop the
  rights they should, a receiver view always comes from a recorded right, and
  no surface exceeds its receiver limit.
- `InheritBound`, what a process the kernel creates inherits. None starts
  with Admin or any other bit the ambient set forbids.
- `ResolverChain`, the five checks of the resolver. A stale epoch, a foreign ASID
  or a token from another boot is refused.
- `WordSet`, the bit-set lemmas the others share.

On 2026-12-19 the corpus holds 198 modules and 1,586 theorems (`lean_specification` in `verification/evidence/EVIDENCE.json`), `RevokeBound` among them for the revoke rule below.

The extraction tier grew through `tools/extraction/sweep.py`. The script
builds a crate around a kernel file, lowers it with Charon, translates it
with Aeneas and keeps the file only if every stage succeeds. Run over 196
candidate files, it kept 117. Nine of those produced Lean that does not
type-check and two collided with an existing crate name, so 106 were added.
Each new crate regenerates from the kernel source without a byte of
difference. The tier now has 391 crates and 1,169 extracted functions, up
from 285 and 978, and the whole project builds with no `sorry`. Six library
functions that Aeneas leaves opaque in the new crates are listed in
`verification/extraction/ASSUMPTIONS.md` with what each one models.

Several of the new crates carry rules this page is about, and their proofs go past the generated ones. Nine boolean rules have closed forms proven, with the security property each implies: no unconfined DMA in a production image, a hardened boot never shares an isolation group, keeping never turns off within a boot, an unmap always invalidates the IOMMU caches. Fifteen more rules carry properties proven on the extracted code. The
hardware broker always clears Bus Master when a driver claims a device, and
memory decoding too for a port-only claim. Decoding is off while a BAR is
sized. A wiped device leaves with no function reset pending and no snoop
bypass. A range whose end overflows 64 bits is treated as touching the
interrupt and device windows, so it is refused. A capsule that does not hold
a device reads its base address as zero. A command ring is never both empty
and full, and page-table address fields never carry a flag bit.
`CapabilityGrantRuleRefinement` proves that the extracted `may_grant` and
`within_envelope` compute exactly the `GrantEnvelope` model for all 64-bit
inputs. `ImageCeilingRuleRefinement` proves the same of the
extracted `over`. The theorems about the models therefore hold of the code
rustc compiles for the kernel.

## From the model to the code

Until this step the five properties were proved about the model, and the
model was held to the code by a generator and by tests. A test checks the
inputs it is given, and a generator can have a bug. For the capability table
and the allowlist bitmap, both are now backed by a proof about the code
itself.

![From the Rust to the model](../media/diagram-formal-refine.svg)

*Figure 8. From the Rust to the model. Sources: [`verification/extraction/lean/NonosExtraction/CapTableRefinement.lean`](../../verification/extraction/lean/NonosExtraction/CapTableRefinement.lean), [`AllowlistRefinement.lean`](../../verification/extraction/lean/NonosExtraction/AllowlistRefinement.lean).*

`verification/extraction/sweep/cap_table` builds the kernel source
`src/syscall/contract/cap_table`, the token type and every `can_*` check it
reads, by `#[path]` from the kernel tree. Charon lowers that code and Aeneas
translates it into `verification/extraction/lean/CapTable`. The theorem
`NonosExtraction.CapTable.is_allowed_is_the_model` then states, for every
syscall the kernel defines, every launcher answer and every process token:

```lean
syscall.contract.is_allowed t n l =
  ok (Formal.capTableAllows (word t.permissions.val) l (tag n))
```

The left side is the code rustc compiles, translated. The right side is the
function the gate theorem in `formal/` is stated over. `word` is the
capability word the list of a token stands for, and `bit_is_two_pow` proves that
it is the word `Capability::bit` in the kernel builds. `tag` is the
ABI number of the syscall, read from the discriminant of the enum. A process token
carries no expiry, and the theorem takes that as its one hypothesis.

The allowlist the gate actually consults is proved the same way.
`verification/extraction/sweep/allowlist` extracts
`src/syscall/contract/allowlist/set.rs` and `decide.rs`. Each process keeps
two bitmaps over the slots of the registry, one answer for a caller that launches
apps and one for a caller that does not. `AllowlistRefinement` proves that
`plain` and `launcher` read bit `s % 64` of word `s / 64`, and that a slot
past the count is refused. It proves that `set` raises exactly the bits it
is asked to and leaves every other slot answer as it was, which is the
step `derive` repeats once per registered slot. `EMPTY`, the list a token
gets when its MAC check fails, permits nothing. `allowed` refuses a number
with no registry slot, and otherwise reads the map the standing of the caller
selects. The hash table of the registry is built by `const fn` at compile time
and Aeneas does not translate it. The theorems are stated for any slot
lookup and any count that fits the bitmap, so they do not depend on it.

The capability-table proof needed three changes.

The first was to one kernel signature. `cap_table::is_allowed` took the
launcher answer as a function pointer, which Aeneas cannot translate. Every
caller passed a constant: the allowlist asks once with each answer, and the
deny-kill path always answers yes. The parameter is now a `bool`. The live
question is still asked lazily, in `allowlist::decide`, which the change does
not touch. `kernel_proofs` passed all 2,056 tests before and after, and the
generated tables came out byte for byte the same.

The second was to define five library calls instead of assuming them. The
table chains its ten groups with `Option::or_else`. `grants` is
`Iterator::any`, `is_valid` uses `Option::map_or` and `Vec::is_empty`, and
the checks that need several capabilities use `Iterator::all`. Aeneas has no
model for these and emits each as an axiom unless it is given one.
`CapTable/FunsExternal.lean` defines each by the behaviour the Rust
documentation states. A definition cannot make Lean inconsistent, and each is
a few lines a reader can hold against the documentation.

The third was to make the model build on both Lean releases. `formal/` is
pinned to Lean 4.15 and the extraction project to 4.30, and two core lemmas
changed names between them. `formal/Formal/Bits.lean` now proves those two
facts itself, so the extraction project imports the model unchanged.

The proof is one theorem per syscall. `tools/extraction/cap_table_rows.py`
writes the 190 rows from the extracted enum and the table of the model, ten to a
module, and lake checks the 19 modules side by side. Each row is handed its model
entry, which Lean checks against the table by `rfl`. A shared tactic then
unfolds the extracted table and the token checks down to membership in the
list of the token, and compares the two sides. CI reruns the script with
`--check`, so a syscall or capability added to the kernel fails the build
until its row is written and proved.

The kernel clock is the one item left opaque. It is declared without a body
in the extraction root, so in Lean it is an `opaque` constant. That asserts
only that a clock reading exists and adds no axiom. No theorem about a
process token depends on what the clock returns.

## What the model leaves out

The README in `formal/` lists every gap. The main ones are these.

The model covers capsules. Kernel-created processes, threads and the Linux
peers the foreign personality supervises are outside it. Threads and
kernel-created processes have an empty grant envelope in the code, which is
the safe value, but the model does not describe how they run.

The order in which `preflight::run` composes its checks, and the signature
loop in `verify/dispatch.rs`, are transcribed from the source into the model
and not executed on the host. The bit rules they compose are executed by the
tests.

The capability table and the allowlist bitmap are proved on the extracted
code. Three parts of the gate are still held to the model by tests alone:
the loop of `derive` over the slots, the token MAC check, and the binding
checks of the resolver. The same is true of the handlers.

Tokens are modelled by subject, epoch, word and allowlist. Signature, boot
session, ASID and expiry checks are taken to pass for a capsule using its own token.
The MAC of the token is checked once, when its allowlist is derived at install,
and a token that fails the check gets an empty list and permits nothing. The
per-call check is opt-in. The model mints every token itself and takes the
MAC check to pass.

Device memory, IRQs and the hardware broker are not in the frame model. The
IOMMU proofs in `verification/lean` and the driver tests cover parts of that
ground.

Steps are atomic. Locks, atomics and interleavings across cores are not
modelled.

Capability words are unbounded natural numbers in Lean and `u64` in Rust. The
generator refuses a capability bit at 64 or above, so the two agree on every
bit that exists.

The signature primitive is a parameter. The theorems say that the check ran
and passed. They do not say that Ed25519 or ML-DSA-65 cannot be forged.

## Reproducing the results

```sh
cd formal
lake build                                   # every theorem checks
scripts/check_axioms.sh                      # 24 headline theorems, two axioms
python3 -I scripts/gen_tables.py --check     # tables match the Rust

cd ../userland/kernel_proofs
cargo +nightly-2026-01-16 test formal_model  # the model held to the code

cd ../..
python3 tools/extraction/regen.py --only cap_table      # Charon and Aeneas, no drift
python3 tools/extraction/regen.py --only allowlist
python3 tools/extraction/cap_table_rows.py --check      # one row per syscall
cd verification/extraction/lean
lake build NonosExtraction.CapTableRefinement NonosExtraction.AllowlistRefinement
```

The `formal` job in `.github/workflows/lean.yml` runs the first three on every
pull request and publishes the axiom profile. The `extraction` job in
`.github/workflows/verify.yml` runs the rest.

## The work in numbers

| Item | Count |
|---|---|
| Lean modules in `verification/lean`, before and after | 191, 201 |
| Theorems in `verification/lean`, before and after | 1,503, 1,604 |
| Extraction crates, before and after | 285, 393 |
| Kernel functions extracted to Lean, before and after | 978, 1,176 |
| Theorems in `verification/extraction`, before and after | 2,222, 2,794 |
| Syscalls whose extracted capability check is proved equal to the model | 190 of 190 |
| Theorems in `formal/` | 119 |
| Headline theorems in `formal/`, each on `propext` and `Quot.sound` only | 24 |
| Lines of Lean in `formal/` | 3,700 |
| Syscalls in the generated table | 190 |
| Capability bits in the generated table | 41 |
| Tests in `kernel_proofs/src/formal_model` | 32 |
| Tests in `kernel_proofs` | 2,056 |
| Kernel changes made because of the proofs | 3 (the grant envelope, the W^X refusal, the revoke bound) |
| Kernel changes made so the code could be proved | 1 (`is_allowed` takes a `bool`; behaviour unchanged) |

The model, its tables and its tests are in [`formal/`](../../formal/) and
[`userland/kernel_proofs/src/formal_model/`](../../userland/kernel_proofs/src/formal_model/).
The figures on this page are drawn by `formal/scripts/diagrams.py` from the
same banner and type as the other kernel diagrams.
