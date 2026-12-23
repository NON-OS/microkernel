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
"""The rollback floor's approvals (NKA-2026-006).

The protected floor pair, counter 0x01000022 and base 0x01000023, is written
only under PolicyAuthorize by the release's P-256 policy key. For each command
the loader writes it with (NV_Increment, NV_Write, NV_WriteLock) and each PCR 4
value the release approves, one per platform family, the key signs
H(approved || "NONOS-ROLLBACK-FLOOR-v1"), approved being PolicyCommandCode of
the command then PolicyPCR over PCR 4 from an empty policy. The loader reads
them from \\EFI\\nonos\\floor.approval: "NONOSFA1", then for each, the command
code (u32 big-endian), the approved policy, r and s (32 bytes each). A file
signed with a development image's scratch key starts "NONOSFD1" instead
(--dev, which only `make dev-floor-approve` passes), and the loader logs it.

    nonos-policy-approve floor --key policy_p256.pem --pcr4 HEX [--pcr4 HEX ...] \\
        [--start] --out floor.approval

--start adds the three entries that name no PCR 4: they start a floor on a
machine whose PCR 4 is not listed, and never raise one; they start none again
while the two indices stand.

Measuring PCR 4 on each shipped platform with the enrolled loader, and signing
with the release key, are release steps; this computes and signs what it is
given. The layout mirrors nonos-bootloader/src/security/tpm_nv (approvals.rs,
policy_digest.rs, start.rs). If either changes, this must change with it, or no floor
write is authorized.
"""

import hashlib
import struct

TPM_CC_POLICY_AUTHORIZE = 0x0000016A
TPM_CC_POLICY_COMMAND_CODE = 0x0000016C
TPM_CC_POLICY_PCR = 0x0000017F
TPM_CC_POLICY_NV_WRITTEN = 0x0000018F
TPM_CC_NV_INCREMENT = 0x00000134
TPM_CC_NV_WRITE = 0x00000137
TPM_CC_NV_WRITE_LOCK = 0x00000138
COMMANDS = (TPM_CC_NV_INCREMENT, TPM_CC_NV_WRITE, TPM_CC_NV_WRITE_LOCK)
FLOOR_REF = b"NONOS-ROLLBACK-FLOOR-v1"
MAGIC = b"NONOSFA1"
DEV_MAGIC = b"NONOSFD1"
# The TPML_PCR_SELECTION of PCR 4 in the SHA-256 bank.
PCR4_SELECTION = struct.pack(">IHB", 1, 0x000B, 3) + bytes([1 << 4, 0, 0])


def sha256(b):
    return hashlib.sha256(b).digest()


def approved(cc, pcr4):
    """PolicyCommandCode(cc), then PolicyPCR over PCR 4 holding `pcr4`."""
    coded = sha256(bytes(32) + struct.pack(">II", TPM_CC_POLICY_COMMAND_CODE, cc))
    return sha256(coded + struct.pack(">I", TPM_CC_POLICY_PCR) + PCR4_SELECTION + sha256(pcr4))


def start(cc):
    """PolicyCommandCode(cc), then PolicyNvWritten: not yet for the first
    increment and the first base write, already for the lock. It names no
    PCR 4; while the indices stand the TPM refuses a second increment or
    write, and a second lock changes nothing."""
    written = cc == TPM_CC_NV_WRITE_LOCK
    coded = sha256(bytes(32) + struct.pack(">II", TPM_CC_POLICY_COMMAND_CODE, cc))
    return sha256(coded + struct.pack(">I?", TPM_CC_POLICY_NV_WRITTEN, written))


def a_hash(approved_policy):
    return sha256(approved_policy + FLOOR_REF)


def auth_policy(key_name):
    """The pair's authPolicy: PolicyAuthorize by the key under FLOOR_REF."""
    first = sha256(bytes(32) + struct.pack(">I", TPM_CC_POLICY_AUTHORIZE) + key_name)
    return sha256(first + FLOOR_REF)


def entry(cc, approved_policy, r, s):
    return struct.pack(">I", cc) + approved_policy + r + s


def approvals(sign, pcr4s, dev=False, starts=False):
    """The file: every command, approved at every PCR 4 in `pcr4s`, signed by
    `sign(digest) -> (r, s)`; with `starts`, then the start of a floor on any
    machine; marked as a development scratch key's when `dev`."""
    out = DEV_MAGIC if dev else MAGIC
    policies = [(cc, approved(cc, pcr4)) for pcr4 in pcr4s for cc in COMMANDS]
    if starts:
        policies += [(cc, start(cc)) for cc in COMMANDS]
    for cc, policy in policies:
        r, s = sign(a_hash(policy))
        out += entry(cc, policy, r, s)
    return out
