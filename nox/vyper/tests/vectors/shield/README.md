# Note-scheme hash vectors, for tests only

`vectors.json` is copied unchanged from NON-OS/STARKs (`spec/shield/`, at
91b28b6, the layouts its transfer AIR proves: `air8/src/shield/hash.rs`).
It fixes nk = H_NK(sk), pk = H_PK(nk), cm = H_CM(pk, v, asset id (0 for ETH,
1 for the pool token), rho), nf = H_NF(nk, cm, pos) and a dummy nullifier
H_NF_DUMMY(seed, 0, 0, 0, 0, 0), each a tagged Poseidon2 sponge.
`tests/shield_notes.py` computes the same hashes and `tests/test_shield_notes.py`
holds it to these vectors.

| File | SHA-256 |
|---|---|
| `vectors.json` | `2f3dd127eb8b9bddb6851f7a4745589ba87ee4920291b2b6594aa5a5b2b86684` |
