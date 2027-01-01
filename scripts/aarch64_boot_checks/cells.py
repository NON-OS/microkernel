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
"""Select the verdict and stop condition for each boot cell."""

from .core import STOP, judge_core, trap_lines
from .desktop_checks import ENDS, judge_desktop
from .exception_checks import ABORT_DETAIL, SP0_LINE, judge_abort, judge_sp0
from .firmware_checks import BENCH_EL0, SME_REFUSED, USER_DONE, judge_capsules, judge_esp, judge_uboot, judge_userspace
from .machine_checks import judge_aic, judge_high, judge_tera
from .processor_checks import FIQ_TOOK, judge_sme, judge_sme_nofa64, judge_timer_fiq
from .stack_checks import OVERFLOW_LINE, judge_overflow, judge_thread_stack
from .tool_checks import judge_tools, tools_over


CELLS = {
    "core": (judge_core, lambda lines: STOP in "\n".join(lines)),
    "trap-sp0": (judge_sp0, lambda lines: any(SP0_LINE.match(t) for t in trap_lines(lines))),
    "trap-kernel-abort": (judge_abort, lambda lines: ABORT_DETAIL in lines),
    "high-ram": (judge_high, lambda lines: STOP in "\n".join(lines)),
    "tera-ram": (judge_tera, lambda lines: STOP in "\n".join(lines)),
    "apple-aic": (judge_aic, lambda lines: any(s in "\n".join(lines) for s in ("[BOOT] refused", STOP))),
    # edk2 restarts the loader after a fatal refusal, so that ends the run too.
    "esp": (judge_esp, lambda lines: any(s in "\n".join(lines) for s in (STOP, "[FATAL]"))),
    "esp-userspace": (judge_userspace,
                      lambda lines: any(s in "\n".join(lines) for s in (USER_DONE, STOP, "[FATAL]"))),
    "trap-stack-overflow": (judge_overflow,
                            lambda lines: sum(bool(OVERFLOW_LINE.match(t)) for t in trap_lines(lines)) >= 2),
    "trap-thread-stack": (judge_thread_stack,
                          lambda lines: any(OVERFLOW_LINE.match(t) for t in trap_lines(lines))),
    "proof-timer-fiq": (judge_timer_fiq, lambda lines: all(line in lines for line in FIQ_TOOK)),
    "proof-sme": (judge_sme, lambda lines: STOP in "\n".join(lines)),
    "proof-sme-nofa64": (judge_sme_nofa64, lambda lines: STOP in "\n".join(lines)),
    "esp-capsules": (judge_capsules,
                     lambda lines: any(s in "\n".join(lines) for s in (BENCH_EL0, "[TIDE-CLASS] FAIL",
                                                                       "[SME-EL0] FAIL", SME_REFUSED,
                                                                       "[SYSCALL-PROOF] FAIL", STOP, "[FATAL]", "[TRAP]"))),
    "esp-desktop": (judge_desktop, lambda lines: any(s in "\n".join(lines) for s in ENDS)),
    "esp-tools": (judge_tools, tools_over),
    "uboot-userspace": (judge_uboot,
                        lambda lines: any(s in "\n".join(lines) for s in (USER_DONE, STOP, "[FATAL]", "[TRAP]"))),
}
