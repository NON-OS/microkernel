# v4 attestation proof vectors

The three attestation proofs `nox_verify` v4 pins, copied unchanged from
NON-OS/STARKs at commit `a41bb8bb0dacfea614acc6fb500d0b96abd78d2b`,
`spec/attest/{kernel,capsule,bootloader}/`, with their public words. Their
keccak256 values below are the ones that commit `spec/attest/MANIFEST.md`
records; `tests/test_v4_header.py` checks every file against them.

| file | bytes | keccak256 |
|---|---:|---|
| `attest-kernel.proof.bin` | 115024 | `c9dd904d7b5b73bf2cb74598a1839d47a37f7ae1e3b3cccb8db76dd8fb1e47f6` |
| `attest-capsule.proof.bin` | 114576 | `1cb0a2cb60ec50d2ccfe2071a2d11d3e2da43ea4f371ac3dddd82a0e9778ec60` |
| `attest-bootloader.proof.bin` | 115280 | `d61d18245d842ce8f0011aa3996ce4de6246577e5da0918c349781e10a87010b` |

Accepted parameter id: `ca819110ed337eeeb9dfa3282d9c0a6c37e5e6eabb45170c2158be0c12117f89`.

`positions.json` holds the 26 query positions, in draw order over the
2^23 domain, that the verifier of v4 draws for each proof. `verify_rounds` in
`nonos-stark/src/air/verify_ext_rounds.rs` returns them but v4 does not
export them for a format-7 proof. They were printed by a copy of that commit
with one test-only accessor around `verify_rounds`, and they are not part of
v4. `tests/test_v4_trees.py` checks, through the shared-path walk, that every
opened value of each proof lies under its committed root at these positions.
At any other position some value does not. The transcript unit is to draw
them itself and be tested against this file.

`transcript.json` holds, for each proof, the tag and the 32-byte state after
the verifier of every transcript event v4 makes, up to the last position drawn:
103 absorbs, grinds and draws, plus the two labels (tag `00`). They were
logged with the `kat` feature of `nonos-stark` at that commit, in the same
copy. `tests/v4_transcript.py` reproduces every state, and from them the
positions in `positions.json`.

`comp_z.json` holds, for each proof, the value of the composition at z that v4
verifier computes from the program image (`compose_ext`), with the trace
length 2^14 and the 48 constraint coefficients. It was recorded through the
same `kat` log, with one added record in the copy. `tests/test_v4_deep.py`
takes it as given. The composition unit is to compute it itself and be
tested against this file.

`attest-program.bin` (3780 bytes) is `spec/attest/program.bin` from that commit, unchanged.
Its keccak256 is `a74b431badf6a9abaa818977b89d2571d2695239aba636464cfcebf0e94b08c1`, the
`program_hash` the `ATTEST` statement pins in `nox_verify/src/statements.rs`.
`nox/vyper/src/v4_program.vy` holds any image it is given to that value.
