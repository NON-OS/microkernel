# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
#
# This program is free software: you can redistribute it and/or modify
# it under the terms of the GNU Affero General Public License as published by
# the Free Software Foundation, either version 3 of the License, or
# (at your option) any later version.
#
# This program is distributed in the hope that it will be useful,
# but WITHOUT ANY WARRANTY; without even the implied warranty of
# MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
# GNU Affero General Public License for more details.
#
# You should have received a copy of the GNU Affero General Public License
# along with this program. If not, see <https://www.gnu.org/licenses/>.

"""Whether a floor.approval file is fit to ship with a release: the check the
seal runs before it writes release media (tools/nonos_seal/floor_gate.py) and
tools/nonos-release-floor-check runs on a published image.

The file is fit when it is the NONOSFA1 file of the release, not a development
NONOSFD1 one; every entry is a floor command whose signature verifies against
the release policy key the loader pins (NONOS_DEVICE_POLICY_PUBKEY, 64 bytes,
x then y); every entry is for a declared boot path or is one of the three that
start a floor (floor.start), so nothing else the key signed ships unseen; and
every (family, boot path) the release declares has an entry for each of the
three commands, approved at its PCR 4. The loader needs all three
to start a floor on a new TPM: the increment, the base write and its lock."""

import struct

from cryptography.exceptions import InvalidSignature
from cryptography.hazmat.primitives import hashes
from cryptography.hazmat.primitives.asymmetric import ec, utils

from . import floor

ENTRY_LEN = 100
# The loader reads at most this many entries (approvals.rs ENTRIES_MAX).
ENTRIES_MAX = 32
MAX_FILE_BYTES = len(floor.MAGIC) + ENTRY_LEN * ENTRIES_MAX
NAMES = {floor.TPM_CC_NV_INCREMENT: "NV_Increment", floor.TPM_CC_NV_WRITE: "NV_Write",
         floor.TPM_CC_NV_WRITE_LOCK: "NV_WriteLock"}


def release_key(raw):
    """The P-256 public key from the loader pinned 64 bytes."""
    if len(raw) != 64:
        raise ValueError(f"the release policy key is 64 bytes (x, y), not {len(raw)}")
    return ec.EllipticCurvePublicNumbers(int.from_bytes(raw[:32], "big"), int.from_bytes(raw[32:], "big"),
                                         ec.SECP256R1()).public_key()


def _verified(key, approved_policy, r, s):
    signature = utils.encode_dss_signature(int.from_bytes(r, "big"), int.from_bytes(s, "big"))
    try:
        key.verify(signature, floor.a_hash(approved_policy), ec.ECDSA(utils.Prehashed(hashes.SHA256())))
        return True
    except InvalidSignature:
        return False


def problems(data, key, declared):
    """Every reason the file `data` (bytes, or None when there is none) is not
    fit to ship, checked against `key` and the `declared` pairs from
    floor_paths.declared. An empty list means it is fit."""
    out = []
    if not declared:
        out.append("the release declares no platform family and boot path (floor_paths.toml)")
    if data is None:
        return out + ["no floor.approval"]
    if data.startswith(floor.DEV_MAGIC):
        return out + ["floor.approval is a development file (NONOSFD1), signed with a scratch key"]
    if not data.startswith(floor.MAGIC):
        return out + ["floor.approval does not start NONOSFA1"]
    body = data[len(floor.MAGIC):]
    if len(body) % ENTRY_LEN or len(body) // ENTRY_LEN > ENTRIES_MAX:
        return out + [f"floor.approval holds {len(body)} bytes of entries: not whole 100-byte entries, "
                      f"or more than {ENTRIES_MAX}"]
    known = {(cc, floor.start(cc)) for cc in floor.COMMANDS}
    known |= {(cc, floor.approved(cc, pcr4)) for _, _, pcr4 in declared for cc in floor.COMMANDS}
    good = set()
    for i in range(0, len(body), ENTRY_LEN):
        cc = struct.unpack(">I", body[i:i + 4])[0]
        policy, r, s = body[i + 4:i + 36], body[i + 36:i + 68], body[i + 68:i + 100]
        if cc not in NAMES:
            out.append(f"entry {i // ENTRY_LEN}: command code {cc:#x} is not a floor command")
        elif not _verified(key, policy, r, s):
            out.append(f"entry {i // ENTRY_LEN}: the signature does not verify against the release policy key")
        elif (cc, policy) not in known:
            out.append(f"entry {i // ENTRY_LEN}: {NAMES[cc]} for no declared boot path and no start")
        else:
            good.add((cc, policy))
    for family, boot, pcr4 in declared:
        for cc in floor.COMMANDS:
            if (cc, floor.approved(cc, pcr4)) not in good:
                out.append(f"{family} {boot}: no valid {NAMES[cc]} approval for PCR 4 {pcr4.hex()}")
    return out
