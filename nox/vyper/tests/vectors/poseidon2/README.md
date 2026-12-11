# Poseidon2 reference, for tests only

`constants.txt` and `vectors.json` are copied unchanged from NON-OS/STARKs
(`spec/poseidon2/`, introduced in 2320fd7, copied). They fix
Poseidon2 over Goldilocks, width 8, x^7, as Plonky3 0.8.0 instantiates it:
the round constants and internal diagonal, permutation and compression test
vectors, the zero subtrees of the note tree, and the root of the empty tree at
height 32. `tests/shield_poseidon.py` transcribes NON-OS/STARKs'
`ref/poseidon2.py` and checks itself against these vectors.

| File | SHA-256 |
|---|---|
| `constants.txt` | `f353b96809cd1ce9e3d4ca502ef0247cb9325c84ad31e722a5c7598f502353c6` |
| `vectors.json` | `58b80e9e491def264d9de1005b1ed77ecd133da81408ab61002f41d8dec03bd6` |
