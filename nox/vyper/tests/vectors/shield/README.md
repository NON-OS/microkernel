# Note-scheme hash vectors, for tests only

`vectors.json` is copied unchanged from NON-OS/STARKs (`spec/shield/`, at
a later change, the layouts its transfer AIR proves: `air8/src/shield/hash.rs`).
It fixes nk = H_NK(sk), pk = H_PK(nk), cm = H_CM(pk, v, asset as five 32-bit
limbs low first, rho), nf = H_NF(nk, cm, pos) and a dummy nullifier
H_NF_DUMMY(seed, 0, 0, 0, 0, 0), each a tagged Poseidon2 sponge.
`tests/shield_change.py` computes the same hashes and `tests/test_shield_change.py`
holds it to these vectors.

| File | SHA-256 |
|---|---|
| `vectors.json` | `fd5fabfbea6542283a9293d4f884379f2735f4f1374c645481583f7bd172e6af` |
