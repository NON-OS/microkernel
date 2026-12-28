# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""Made-up signed kernels and sealed images for the tests of the lane, and a
stand-in loader that refuses them by the rules of the real one."""

import struct

from nonos_seal.media import ESP_MB

from . import footer, words


def kernel(body=b"\x7fELF" + bytes(range(256)) * 8, sig=b"S" * 96, proof=b"P" * 40, rollback=7, version=1):
    """A kernel.bin as the seal lays it: kernel, signature, proof, footer."""
    k_off, s_off = 0, len(body)
    p_off = s_off + len(sig)
    total = p_off + len(proof) + footer.SIZE
    foot = struct.pack(footer.FORMAT, footer.MAGIC, version, 1, 1, 2, 0, total, k_off, len(body), s_off, len(sig),
                       p_off if proof else 0, len(proof), 3, b"\0" * 4, rollback, b"\0" * 4)
    return body + sig + proof + foot


def fat16(files):
    """A FAT16 volume holding `files`, {("EFI", "NONOS", "KERNEL.BIN"): bytes}."""
    bps, clusters, root_entries = 512, 4200, 64
    fat_sectors = ((clusters + 2) * 2 + bps - 1) // bps
    root_sectors = root_entries * 32 // bps
    heap = (1 + fat_sectors + root_sectors) * bps
    data = bytearray(heap + clusters * bps)
    data[0:3] = b"\xeb\x3c\x90"
    struct.pack_into("<HBHBHH", data, 11, bps, 1, 1, 1, root_entries, 1 + fat_sectors + root_sectors + clusters)
    struct.pack_into("<H", data, 22, fat_sectors)
    data[510:512] = b"\x55\xaa"
    fat, nxt = bps, [2]
    struct.pack_into("<HH", data, fat, 0xFFF8, 0xFFFF)

    def put(body):
        n = max(1, (len(body) + bps - 1) // bps)
        first = nxt[0]
        for i in range(n):
            struct.pack_into("<H", data, fat + 2 * (first + i), first + i + 1 if i < n - 1 else 0xFFFF)
        at = heap + (first - 2) * bps
        data[at:at + len(body)] = body
        nxt[0] += n
        return first

    def entry(name, first, size, folder):
        base, _, ext = name.upper().partition(".")
        return (base.ljust(8).encode() + ext.ljust(3).encode() + bytes([0x10 if folder else 0x20]) + bytes(8)
                + struct.pack("<H", 0) + bytes(4) + struct.pack("<HI", first, size))

    def folder(tree):
        raw = b""
        for name, sub in sorted(tree.items()):
            if isinstance(sub, dict):
                raw += entry(name, put(folder(sub)), 0, True)
            else:
                raw += entry(name, put(sub), len(sub), False)
        return raw

    tree = {}
    for path, body in files.items():
        at = tree
        for name in path[:-1]:
            at = at.setdefault(name, {})
        at[path[-1]] = body
    root = folder(tree)
    data[(1 + fat_sectors) * bps:(1 + fat_sectors) * bps + len(root)] = root
    return bytes(data)


def image(path, kernel_bytes, loader=b"loader"):
    """A sealed-image stand-in at `path`: its system partition where QEMU
    reads it, holding the kernel and the loader."""
    with open(path, "wb") as f:
        f.seek(ESP_MB << 20)
        f.write(fat16({("EFI", "NONOS", "KERNEL.BIN"): kernel_bytes, ("EFI", "BOOT", "BOOTX64.EFI"): loader}))
    return path


def regions(data):
    """(kernel, signature, proof) of a kernel.bin."""
    f = footer.read(data)
    return (data[f.kernel_off:f.kernel_off + f.kernel_size], data[f.sig_off:f.sig_off + f.sig_size],
            data[f.proof_off:f.proof_off + f.proof_size])


class Keys:
    """What the release keys signed and the boot root enrolled: a stand-in
    for the signature and proof checks of the real loader."""

    def __init__(self):
        self.signed, self.attested = set(), set()

    def sign(self, data, attested=True):
        k, s, p = regions(data)
        self.signed.add((k, s, footer.read(data).rollback))
        if attested:
            self.attested.add((k, p))
        return data


def loader(data, keys, floor):
    """The serial log of the real loader's checks on `data`, in their order
    (nonos-bootloader/src/boot/crypto/run.rs): footer, signature with the
    proof, then the rollback floor."""
    try:
        k, s, p = regions(data)
        index = footer.read(data).rollback
    except footer.FooterError:
        return f"[INFO] kernel_verify: No production footer - computing raw hash\r\n{words.REFUSED['unsigned']}\r\n"
    if (k, s, index) not in keys.signed:
        return f"{words.REFUSED['signature']}\r\n"
    if (k, p) not in keys.attested:
        return f"{words.REFUSED['attestation']}\r\n"
    if index < floor:
        return f"[INFO] rollback: floor {floor} index {index}\r\n{words.REFUSED['rollback']}\r\n"
    return f"[INFO] rollback: floor {floor} index {index}\r\n{words.BOOTED}\r\n[INIT] Starting\r\n"


class Machine:
    """One QEMU machine for walk: a fresh boot lays the image's kernel and a
    new TPM; a kept one boots whatever kernel was placed; a kernel that boots
    raises the floor to its index, as commit_rollback does."""

    def __init__(self, base, keys, dead=(), fail=(), bypass=False):
        self.base, self.keys, self.dead, self.fail, self.bypass = base, keys, set(dead), set(fail), bypass
        self.esp, self.floor, self.boots, self.placed = None, 0, [], []

    def boot(self, name, fresh):
        self.boots.append((name, fresh))
        if fresh:
            self.esp, self.floor = self.base, 0
        if name in self.dead:
            return ""
        if name in self.fail:
            return "BdsDxe: failed to load Boot0001\r\n"
        log = ("[WARN] DEV MODE - SECURITY BYPASSED\r\n" if self.bypass else "") + loader(self.esp, self.keys, self.floor)
        if words.BOOTED in log:
            self.floor = max(self.floor, footer.read(self.esp).rollback)
        return log

    def place(self, data):
        self.placed.append(data)
        self.esp = data
