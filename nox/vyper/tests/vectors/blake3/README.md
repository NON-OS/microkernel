# BLAKE3 official test vectors

`test_vectors.json` is `test_vectors/test_vectors.json` from BLAKE3-team/BLAKE3
at tag 1.8.2, unchanged (SHA-256
`dcb91ea8accc77e6d6e632af7cdc1a99a9f3ae78cf648da595c7d064db32f624`). Each case
is an input length; the input is the bytes 0, 1, ..., 250 repeated, and `hash`
is the extended output whose first 32 bytes are the default BLAKE3 hash.
`tests/test_bond_blake3.py` holds `nox/vyper/src/bond_blake3.vy` to every case of at
most 1,024 bytes, the one chunk the contract hashes: lengths 0 to 8, 63, 64,
65, 127, 128, 129, 1,023 and 1,024.
