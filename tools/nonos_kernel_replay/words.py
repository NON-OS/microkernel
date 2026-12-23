# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The words on serial the kernel-replay lane judges a boot by, in one table.

Each is read from the text the loader and the kernel write today, with the
place that writes it. When the loader's lines change, this file is the one
edit: no other file of the lane holds a line of the loader.

A refusal ends in fatal_reset (nonos-bootloader/src/boot/util/reset.rs),
which writes "[FATAL] " and its reason to the console before the reset, so
each refusal is known by that line and no other."""

import re

# Why the loader refused, by the check that refused.
REFUSED = {
    # boot/crypto/signature/error.rs, handle_invalid_signature
    "signature": "[FATAL] kernel signature invalid",
    # boot/crypto/signature/error.rs, handle_failed_attestation
    "attestation": "[FATAL] kernel self-attestation invalid",
    # boot/crypto/signature/error.rs, handle_no_signature
    "unsigned": "[FATAL] kernel not signed",
    # boot/crypto/rollback/floor.rs, held
    "rollback": "[FATAL] rollback index below the floor",
}

# The kernel ran: the first line it writes (src/kernel_core/init/entry/microkernel_init.rs).
BOOTED = "[NONOS] Microkernel init"

# The development override skips the signature (nonos-bootloader/src/entry/mode.rs):
# a boot that prints it shows nothing about the checks.
BYPASSED = "DEV MODE - SECURITY BYPASSED"

# The loader's line when no TPM floor holds the index (boot/crypto/rollback/floor.rs).
NO_FLOOR = "no TPM floor: an older signed kernel would boot"

# Every refusal line of fatal_reset, whatever its reason.
FATAL = re.compile(r"\[FATAL\] ([^\r\n]*\S)")
