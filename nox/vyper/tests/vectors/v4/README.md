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
