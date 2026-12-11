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
"""A NONOS program for x86_64 run on a Linux host, the probe standing for
the kernel and a directory for the store (userland/nonos_go/test/probe.sh).

The Go port makes the calls of the kernel itself (nonos-sys-v1: the number in
rax, a SYSCALL instruction), so the probe sits where the kernel does: each
call instruction of each thread stops under ptrace and is answered from
abi/syscalls.toml, by this host for memory, futexes and threads, and by
the probe for the clocks, the arguments, the file service over IPC and the
children of a program. The report names every call made, the capabilities
the calls ask for, the most the store held against each of its bounds,
and every call, file operation or service the probe had no answer for.
What a run shows is a prediction of a booted run and no more: the probe
checks no signature, starts its first program whatever its size, never
refuses a spawn for the bytes in flight, and counts a file of the store
by its length."""
