# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The footer of a signed kernel.bin, and the kernels made from one for the
refusal cases.

The loader reads the last 64 bytes of kernel.bin as its footer
(nonos-bootloader/src/image_format/footer.rs, parse/bytes.rs): where the
kernel, its signature and its proof lie in the file, and the rollback index
the signature covers. Each made kernel differs from the signed one exactly
as its case says, and in nothing else."""

import collections
import struct

SIZE = 64
MAGIC = b"NONOSIMG"
VERSION = 1
FORMAT = "<8sHHBBHQ7I4sI4s"
Footer = collections.namedtuple("Footer", "version flags hash_alg sig_alg total kernel_off kernel_size "
                                          "sig_off sig_size proof_off proof_size image_version rollback")


class FooterError(ValueError):
    pass


def read(data):
    """The footer of `data`, every region of it inside the file before the
    footer; FooterError otherwise."""
    if len(data) < SIZE or data[-SIZE:-SIZE + 8] != MAGIC:
        raise FooterError("no NONOSIMG footer at the end of kernel.bin")
    f = struct.unpack(FORMAT, data[-SIZE:])
    foot = Footer(f[1], f[2], f[3], f[4], f[6], *f[7:14], f[15])
    if foot.version != VERSION:
        raise FooterError(f"footer version {foot.version}, not {VERSION}")
    if foot.total != len(data):
        raise FooterError(f"the footer says {foot.total} bytes, the file has {len(data)}")
    end = len(data) - SIZE
    for name, off, size in (("kernel", foot.kernel_off, foot.kernel_size), ("signature", foot.sig_off, foot.sig_size),
                            ("proof", foot.proof_off, foot.proof_size)):
        if off + size > end:
            raise FooterError(f"the {name} region ends past the footer")
    if foot.kernel_size == 0 or foot.sig_size == 0:
        raise FooterError("no kernel or no signature region")
    return foot


def flip(data, at):
    return data[:at] + bytes([data[at] ^ 0x01]) + data[at + 1:]


def cut(data):
    """`data` cut to half its length, so the loader finds no footer at its end."""
    n = len(data) // 2
    while n >= SIZE and data[n - SIZE:n - SIZE + 8] == MAGIC:
        n -= 1
    return data[:n]


def made(case, data):
    """The kernel of a made case from the signed kernel `data`."""
    foot = read(data)
    if case == "wrong-signature":
        return flip(data, foot.sig_off + foot.sig_size - 1)
    if case == "changed-byte":
        return flip(data, foot.kernel_off + foot.kernel_size // 2)
    if case == "wrong-proof":
        if foot.proof_size == 0:
            raise FooterError("this kernel has no proof region, so no wrong proof can be made of it")
        return flip(data, foot.proof_off + foot.proof_size // 2)
    if case == "cut-image":
        return cut(data)
    raise FooterError(f"no way to make {case}")


def given(case, data, base):
    """Hold a kernel built elsewhere for `case` to what it must be beside the
    signed kernel `base`; FooterError when it cannot show the case."""
    foot, ours = read(data), read(base)
    if data == base:
        raise FooterError("the same kernel as the one under test")
    if case == "older-index" and foot.rollback >= ours.rollback:
        raise FooterError(f"rollback index {foot.rollback}, not below {ours.rollback} of the kernel under test")
    if case == "wrong-epoch" and foot.rollback < ours.rollback:
        raise FooterError(f"rollback index {foot.rollback} is below {ours.rollback}: the floor would refuse it first")
    if case == "wrong-epoch" and region(data, foot, "kernel") == region(base, ours, "kernel") \
            and region(data, foot, "sig") == region(base, ours, "sig"):
        # The boot epoch is built into the kernel, so a kernel of another
        # epoch differs in its code; one that differs only in its proof is a
        # changed proof, which the wrong-proof case already shows.
        raise FooterError("the kernel and signature of the kernel under test: only its proof differs")
    return data


def region(data, foot, name):
    off, size = {"kernel": (foot.kernel_off, foot.kernel_size), "sig": (foot.sig_off, foot.sig_size)}[name]
    return data[off:off + size]
