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
"""Test CPU and thread stack guard verdicts."""

from .stack_checks import OVERFLOW_THROUGH


def stack_cases():
    """Return the boot log cases and expected verdicts."""
    good_thread = [
        "[TRAP-PROOF] thread stacks a=0xFFFFFE8001208000 b=0xFFFFFE8001218000 in use=2",
        "[TRAP-PROOF] stack a held 0x0000000000005A5A 0x000000000000A5A5; freed=1 translates=0 in use=1",
        "[TRAP-PROOF] cpu=0 recursing from sp=0xFFFFFE8001217DB0",
        "[TRAP] kernel stack overflow cpu=0 stack=0xFFFFFE8001210000..0xFFFFFE8001218000 "
        "esr=0x0000000096000047 far=0xFFFFFE800120FFC0 elr=0xFFFF8000401ED85C "
        "spsr=0x0000000000400005 sp=0xFFFFFE800120FFD0",
    ]
    good_overflow = [
        "[TRAP-PROOF] cpu=1 recursing from sp=0xFFFFFE8000027DA0",
        "[TRAP] kernel stack overflow cpu=1 stack=0xFFFFFE8000020000..0xFFFFFE8000028000 "
        "esr=0x0000000096000047 far=0xFFFFFE800001FFB0 elr=0xFFFF8000400E9820 "
        "spsr=0x00000000004003C5 sp=0xFFFFFE800001FFC0",
        OVERFLOW_THROUGH,
        "[TRAP-PROOF] cpu=0 recursing from sp=0xFFFFFE8000017C10",
        "[TRAP] kernel stack overflow cpu=0 stack=0xFFFFFE8000010000..0xFFFFFE8000018000 "
        "esr=0x0000000096000047 far=0xFFFFFE800000FFA0 elr=0xFFFF8000400E9820 "
        "spsr=0x0000000000400005 sp=0xFFFFFE800000FFB0",
    ]
    # Without the vector stack check, a fault on CPU 1 reached the stack on CPU 0.
    unchecked_overflow = [
        "[TRAP-PROOF] cpu=1 recursing from sp=0xFFFFFE8000027DA0",
        "[TRAP] KERNEL FATAL TRAP: Arithmetic esr=0x0000000096000047 elr=0xFFFF8000400E7FEC "
        "sp=0xFFFFFE8000017F80 origin=EL1",
        "[TRAP-PROOF] cpu=1 never stopped",
        "[TRAP-PROOF] cpu=0 recursing from sp=0xFFFFFE8000017C10",
    ]
    return [
        ("trap-thread-stack", good_thread, True),
        ("trap-thread-stack", [good_thread[0], good_thread[1].replace("translates=0", "translates=1")]
         + good_thread[2:], False),
        ("trap-thread-stack", [good_thread[0], good_thread[1].replace("freed=1", "freed=0")]
         + good_thread[2:], False),
        ("trap-thread-stack", [good_thread[0], good_thread[1].replace("in use=1", "in use=2")]
         + good_thread[2:], False),
        ("trap-thread-stack", [good_thread[0].replace("in use=2", "in use=3")] + good_thread[1:], False),
        ("trap-thread-stack", good_thread[:3] + [good_thread[3].replace(
            "stack=0xFFFFFE8001210000..0xFFFFFE8001218000", "stack=0xFFFFFE8001200000..0xFFFFFE8001208000")], False),
        ("trap-thread-stack", good_thread[:3], False),
        ("trap-thread-stack", [good_thread[0].replace("a=0xFFFFFE8001208000", "a=0xFFFFFE8000018000")]
         + good_thread[1:], False),
        ("trap-thread-stack", good_thread + ["[NONOS] boot log held; starting userspace"], False),
        ("trap-stack-overflow", good_overflow, True),
        ("trap-stack-overflow", unchecked_overflow, False),
        ("trap-stack-overflow", good_overflow[:3], False),
        ("trap-stack-overflow", [good_overflow[i] for i in (0, 4, 2, 3, 1)], False),
        ("trap-stack-overflow", [line for line in good_overflow if line != OVERFLOW_THROUGH], False),
        ("trap-stack-overflow", [good_overflow[0], good_overflow[1].replace("FFB0 elr", "8FB0 elr")]
         + good_overflow[2:], True),
        ("trap-stack-overflow", [good_overflow[0], good_overflow[1].replace("far=0xFFFFFE800001FFB0",
                                                                             "far=0xFFFFFE8000017FB0")]
         + good_overflow[2:], False),
        ("trap-stack-overflow", [good_overflow[0], good_overflow[1].replace("cpu=1 stack=0xFFFFFE8000020000",
                                                                             "cpu=1 stack=0xFFFFFE8000010000")]
         + good_overflow[2:], False),
        ("trap-stack-overflow", [good_overflow[0], good_overflow[1].replace("96000047", "96000007")]
         + good_overflow[2:], False),
        ("trap-stack-overflow", good_overflow[:4] + [good_overflow[4].replace("sp=0xFFFFFE800000FFB0",
                                                                               "sp=0xFFFFFE8000017C10")], False),
        ("trap-stack-overflow", good_overflow + ["[NONOS] Core ready"], False),
        ("trap-stack-overflow", good_overflow + ["qemu-system-aarch64: terminating on signal 15"], True),
    ]
