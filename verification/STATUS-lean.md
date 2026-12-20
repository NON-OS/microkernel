# Verification status: Lean and CI pinning

Part of [the verification status](STATUS.md): the three Lean packages and
their results, and the tool versions the continuous integration pins.

## Lean

Three packages, each with its own pinned toolchain:

```sh
( cd verification/lean && lake build )             # Lean v4.15.0
( cd formal && lake build )                         # Lean v4.15.0
( cd verification/extraction/lean && lake build )   # Lean v4.30.0-rc2
```

Result:

```text
verification/lean              Build completed successfully.  1586 theorems, 155 modules
formal                         Build completed successfully.
verification/extraction/lean   Build completed successfully (5795 jobs).  0 errors, 0 sorryAx
```

`verification/lean` states the code properties and names the Rust proof that
discharges each; the mapping is in `lean/README.md`. `formal` is the
specification of the capability core and its invariants. The extraction
package proves Aeneas-generated Lean from the Rust of the kernel against that
specification. Its trusted holes are the 18 in `extraction/holes.md`, held
by `tools/ratchets/proof_holes.py`, and its axioms are those in
`extraction/ASSUMPTIONS.md`, held by `tools/ratchets/stated_axioms.py`.

## CI pinning

- Kani: `model-checking/kani-github-action@v1`, `kani-version: "0.67.0"`.
- Verus: `release/0.2026.06.28.1847ab3`, asset
  `verus-0.2026.06.28.1847ab3-x86-linux.zip`.
- Lean: the `lean-toolchain` of each package, installed by elan.
