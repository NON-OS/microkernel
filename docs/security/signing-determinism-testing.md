# Deterministic signing: what is still random, and the tests

This page covers what stays random after the change, and how determinism is tested.

## What is still random

Key generation draws from the system, as it must, and refuses a failed draw.
The enroll key and every signing key are therefore made once and kept: a key
made again changes every root and signature made with it, which
`tools/nonos-image-twice` names when it happens between its two builds.

## How it is tested

`scripts/check_sign_host_only.py`, a step of `nonos-ci/local-checks.sh`, walks the path
dependencies of the kernel, the loader and every capsule, and fails, naming
the chain, if nonos-sign is in any of them: the deterministic signer is never
linked into code that runs on a NONOS machine.

`a_manifest_signs_to_the_same_bytes_twice_by_either_path_and_verifies` signs
one manifest twice through the trait and once through the dispatch: all
three are the same bytes, they verify under both verifiers, and another body
neither verifies nor signs the same
([`nonos-sign/src/algs/mldsa65/tests.rs:56`](../../nonos-sign/src/algs/mldsa65/tests.rs#L56 "a_manifest_signs_to_the_same_bytes_twice_by_either_path_and_verifies")). The neighbouring tests check that
a failed system draw refuses a key but never touches a signature, and that the
zero mode never reaches a key pair while both run at once.

`nonos-stark-enroll selftest` holds the derivation: the PRF repeats, and
another key, another tag or another split of the parts each give another
output; one key and one input list enroll to the same root and trailers
twice; each of the prover three attempts and another format get their
own blinding; and proofs of one slot under two keys differ and both verify
(`nonos-stark-enroll/src/selftest_derive.rs`).

`tools/nonos_release_tests/test_p256.py` holds the P-256 side: one key and
one digest give one (r, s), which verifies; another digest or another key
gives another; and `boot_root.sign` gives the same record twice.
