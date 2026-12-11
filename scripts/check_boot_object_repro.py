#!/usr/bin/env python3
# NONOS Operating System (AGPL-3.0-or-later)
"""Two builds of one Apple boot object, or of its .sig, must be the same bytes
outside their ML-DSA-65 signatures.

ML-DSA-65 signs hedged (FIPS 204 recommended mode, nonos-sign through
PQClean), so each signing draws fresh randomness and those bytes differ from
build to build. Everything else is deterministic: the stage, the kernel, its
Ed25519 signature, its enrolment trailer, the footer.

A release signature blob (the release_signature_blob.rs of sign-kernel) is the
magic NKRSIG2\\0, the Ed25519 key id, the Ed25519 signature, the ML-DSA-65 key
id, then the ML-DSA-65 signature. In a signed kernel the enrolment trailer
(magic NATTV4) follows it at once, or the 64-byte image footer (NONOSIMG)
when there is no trailer. Only a blob found so is masked, never a stray copy
of the magic in code, and only its ML-DSA-65 signature. A .sig file is one
blob alone, signing boot.bin, whose own ML-DSA-65 bytes differ; so both of
its signatures are masked and its magic and key ids compared. Any other
differing byte, a length that differs, or a blob in one build and not the
other fails.

    check_boot_object_repro.py A/boot.bin B/boot.bin
    check_boot_object_repro.py A/boot.bin.sig B/boot.bin.sig
    check_boot_object_repro.py --self-test
"""

import os
import sys

BLOB_MAGIC = b"NKRSIG2\0"
FOLLOWERS = (b"NATTV4\0\0", b"NONOSIMG")
ED_AT = 8 + 32
PQ_AT = 8 + 32 + 64 + 32
PQ_LEN = 3309
BLOB_LEN = PQ_AT + PQ_LEN


def blobs(data):
    """Starts of the signature blobs in `data`: the whole of a .sig, or each
    magic a trailer or footer follows at the end of the blob."""
    if len(data) == BLOB_LEN and data.startswith(BLOB_MAGIC):
        return [0]
    found, at = [], data.find(BLOB_MAGIC)
    while at >= 0:
        if data[at + BLOB_LEN:at + BLOB_LEN + 8] in FOLLOWERS:
            found.append(at)
        at = data.find(BLOB_MAGIC, at + 1)
    return found


def compare(a, b):
    """The reasons `a` and `b` are not one build; empty when they are."""
    if len(a) != len(b):
        return [f"lengths differ: {len(a)} and {len(b)}"]
    starts = blobs(a)
    if starts != blobs(b):
        return [f"signature blobs differ in place: {blobs(a)} and {blobs(b)}"]
    masked = [(s + PQ_AT, s + BLOB_LEN) for s in starts]
    if len(a) == BLOB_LEN and starts == [0]:
        masked.append((ED_AT, ED_AT + 64))
    odd = [i for i in range(len(a)) if a[i] != b[i]
           and not any(lo <= i < hi for lo, hi in masked)]
    if odd:
        return [f"{len(odd)} bytes differ outside the ML-DSA-65 signatures, first at {odd[0]:#x}"]
    return []


def blob(fill):
    return BLOB_MAGIC + bytes(32) + bytes([7]) * 64 + bytes(32) + bytes([fill]) * PQ_LEN


def self_test():
    body = bytes(range(256)) * 40 + BLOB_MAGIC + bytes(64)
    image = lambda fill: body + blob(fill) + b"NATTV4\0\0" + bytes(56) + b"tail"
    a, b = image(1), image(2)
    cases = [
        (a, b, True),
        (blob(1), blob(9), True),
        (a, a[:-1] + b"X", False),
        (a, b[:100] + b"\xff" + b[101:], False),
        (a, b[:len(body) + 50] + b"\0" + b[len(body) + 51:], False),
        (a, b + b"!", False),
        (a, body + blob(2) + b"NOTAFOOT" + bytes(56) + b"tail", False),
        (body + blob(1) + b"NONOSIMG" + bytes(56), body + blob(3) + b"NONOSIMG" + bytes(56), True),
        (blob(1), blob(1)[:9] + b"\xff" + blob(1)[10:], False),
    ]
    wrong = [i for i, (x, y, ok) in enumerate(cases) if (not compare(x, y)) != ok]
    if wrong or blobs(a) != [len(body)]:
        print(f"boot-object-repro: self-test failed on cases {wrong}")
        return 1
    print(f"boot-object-repro: self-test passed, {len(cases)} cases")
    return 0


def main(argv):
    if argv == ["--self-test"]:
        return self_test()
    if len(argv) != 2 or not all(os.path.isfile(p) for p in argv):
        print(__doc__)
        return 2
    a, b = (open(p, "rb").read() for p in argv)
    failed = compare(a, b)
    for f in failed:
        print(f"boot-object-repro: {f}")
    if not failed:
        print(f"boot-object-repro: ok, {len(blobs(a))} ML-DSA-65 signature(s) masked, all else identical")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
