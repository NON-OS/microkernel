#!/usr/bin/env bash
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

# The shrink-only counts of the tree: each count is held at or under its
# baseline in nonos-ci/baselines (nonos-ci/check-baseline.sh), which only
# falls. Each is a grep, so the whole takes a second or two.
#   bash nonos-ci/count-baselines.sh       every count, exit 1 if one is over
# nonos-ci/run-static-checks.sh sources it, and its run_baseline marks the
# run failed; the local gate runs it on its own.
if [ "${BASH_SOURCE[0]}" = "$0" ]; then
	set -uo pipefail
	cd "$(dirname "$0")/.."
	baselines_dir="nonos-ci/baselines"
	helper="nonos-ci/check-baseline.sh"
	fail=0
	run_baseline() {
		if ! bash "${helper}" "$1" "$2" "$3"; then
			fail=1
		fi
	}
	count_baselines_alone=1
fi

cfg_count="$( { grep -rn 'cfg(target_arch' src --include='*.rs' || true; } | { grep -v '^src/arch/' || true; } | wc -l | tr -d '[:space:]')"
run_baseline 'cfg(target_arch) outside src/arch' "${baselines_dir}/cfg-target-arch-count.txt" "${cfg_count}"

mem_count="$( { grep -rn 'crate::mem::' src --include='*.rs' || true; } | wc -l | tr -d '[:space:]')"
run_baseline 'crate::mem::* use sites' "${baselines_dir}/crate-mem-uses.txt" "${mem_count}"

sched_count="$( { grep -rn 'crate::sched::' src --include='*.rs' || true; } | wc -l | tr -d '[:space:]')"
run_baseline 'crate::sched::* use sites' "${baselines_dir}/crate-sched-uses.txt" "${sched_count}"

# Direct `crate::arch::x86_64::*` imports outside `src/arch/`. Generic
# kernel code should reach the platform through the `Arch` trait
# (`src/arch/abi.rs`); a direct path import is an arch-leak. Shrink
# only.
arch_leak_count="$( { grep -rn 'crate::arch::x86_64::' src --include='*.rs' || true; } | { grep -v '^src/arch/' || true; } | wc -l | tr -d '[:space:]')"
run_baseline 'crate::arch::x86_64::* outside src/arch' "${baselines_dir}/arch-x86_64-uses.txt" "${arch_leak_count}"

# `CURRENT_PID` is a global atomic written by the scheduler, the
# initial bootstrap path, and the arch-local context-switch barrier
# (multi-arch: each backend writes the pid at switch_to_user_pcb).
# Once SMP goes live this state has to move to per-CPU storage (see
# docs/hardware/cpu_smp_model.md finding #2). Every additional writer
# outside the canonical owners is a new SMP hazard, so the baseline
# is shrink-only.
current_pid_writers="$( { grep -rn 'CURRENT_PID\.store' src --include='*.rs' || true; } | { grep -vE '^src/(process/(scheduler/|core/(api|init|suspend|table))|arch/(x86_64|aarch64|riscv64)/context/switch/)' || true; } | wc -l | tr -d '[:space:]')"
run_baseline 'CURRENT_PID writers outside scheduler/core' "${baselines_dir}/current-pid-writers.txt" "${current_pid_writers}"

# Deprecated VMM shim. Canonical owner is `memory::paging::manager`.
# Migration baseline: count must only shrink. Bump down each time a
# caller is moved off `memory::virt::*`.
virt_count="$( { grep -rn 'memory::virt' src --include='*.rs' || true; } | { grep -v '^src/memory/virt/' || true; } | { grep -v '^src/memory/mod.rs' || true; } | wc -l | tr -d '[:space:]')"
run_baseline 'memory::virt deprecated-shim use sites' "${baselines_dir}/memory-virt-uses.txt" "${virt_count}"

# The design system: colours come from nonos_toolkit::design, not literals.
# Each app the design system covers holds its count of eight-digit hex
# literals (how an ARGB colour is written) at or under its baseline, which
# only falls (design-colour-literals.notes.md).
for app in capsule_setup_wizard capsule_desktop_shell capsule_terminal capsule_city; do
    design_count="$( { grep -rnoE '0x[0-9A-Fa-f]{2}_?[0-9A-Fa-f]{2}_?[0-9A-Fa-f]{2}_?[0-9A-Fa-f]{2}\b' "userland/${app}/src" --include='*.rs' || true; } | wc -l | tr -d '[:space:]')"
    run_baseline "${app} colour literals outside the design system" "${baselines_dir}/design-colour-literals-${app}.txt" "${design_count}"
done

# Local-only TLB invalidation must stay inside the paging manager
# and its arch backends. Once the SMP shootdown wrapper lands
# (`flush_tlb_one_smp` etc.), this baseline is the migration target:
# every caller that issues a local-only `invlpg` becomes a candidate
# for the cross-CPU variant. A new caller outside the listed paths
# is a silent local flush that would skip cross-CPU invalidation
# the moment APs go live, so the count is shrink-only.
tlb_local_callers="$( { grep -rn 'tlb::invalidate_page\|tlb::invalidate_all' src --include='*.rs' || true; } | { grep -v '^src/memory/paging/' || true; } | { grep -v '^src/arch/' || true; } | wc -l | tr -d '[:space:]')"
run_baseline 'tlb::invalidate_* callers outside paging/arch' "${baselines_dir}/tlb-local-callers.txt" "${tlb_local_callers}"

if [ -n "${count_baselines_alone:-}" ]; then
	exit "${fail}"
fi
