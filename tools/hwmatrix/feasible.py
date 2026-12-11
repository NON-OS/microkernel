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

"""Whether this runner can boot a row as asked, and if not, why, by name.

A row whose CPU model QEMU cannot give the guest whole under TCG is never
booted with the features quietly gone: AVX-512 and AMX exist only under KVM,
so such a row waits for a runner with /dev/kvm. The other TCG gaps (x2apic,
pcid and the like) do not stop the row; the record lists them."""

from collections import namedtuple

Runner = namedtuple("Runner", "kvm mem_gb emulators firmware swtpm dropped")

RUN = "run"
NEEDS_KVM = "needs-kvm"
RUNNER_LIMIT = "runner-limit"
MISSING_TOOL = "missing-tool"
KINDS = (RUN, NEEDS_KVM, RUNNER_LIMIT, MISSING_TOOL)

# Feature names as QEMU "TCG doesn't support requested feature" warning
# prints them, by the prefix that makes a row need KVM.
KVM_ONLY = ("avx512", "amx-")


def needs_kvm(dropped):
    """The dropped features only KVM can give, in the order QEMU named them."""
    return tuple(f for f in dropped if f.startswith(KVM_ONLY))


def decide(row, runner):
    """(kind, reason). The first thing this runner lacks wins, in the order a
    person setting up a runner would fix them."""
    if not runner.emulators.get(row.arch, False):
        return MISSING_TOOL, f"no qemu-system-{row.arch} on this runner"
    if not runner.firmware.get(row.firmware, False):
        return MISSING_TOOL, f"no {row.firmware} firmware on this runner"
    if row.tpm and not runner.swtpm:
        return MISSING_TOOL, "no swtpm on this runner"
    if row.mem_gb > runner.mem_gb:
        return RUNNER_LIMIT, f"{row.mem_gb} GiB asked, the runner has {runner.mem_gb} GiB"
    if not runner.kvm:
        kvm_only = needs_kvm(runner.dropped.get(row.cpu, ()))
        if kvm_only:
            return NEEDS_KVM, f"TCG lacks {', '.join(kvm_only)}"
    return RUN, ""
