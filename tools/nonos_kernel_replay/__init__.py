# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The kernel-replay lane: the real loader under QEMU, offered kernels it must
refuse, each refusal known by the loader's own words on serial.

Each case boots twice on one machine. First its control, the sealed image as
it is, with a new data disk and TPM: it must reach the kernel, which raises
the rollback floor to the index of that kernel. Then the case: the same
machine kept (its TPM, data disk, EFI variables and system partition), with
EFI/nonos/kernel.bin on the system partition swapped for the case's kernel.
The case passes only when the loader refuses it with the line of the check
that should refuse it, no other refusal and no kernel line (words.py).

cases.py lists the cases; footer.py makes the kernels; judge.py reads a boot;
walk.py runs them; tools/nonos-kernel-replay is the command."""
