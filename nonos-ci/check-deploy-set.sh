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

# The Vyper set in nox/vyper is the only deployable set of NOX contracts.
# The Solidity set in nox/package/contracts is a test reference for the
# differential fuzz in nox/vyper/tests and is never deployed, so no deploy
# script may import or name it. A deploy script here is any *.s.sol file,
# nox/vyper/tools/deploy_plan.py, nox/vyper/tools/shield_plan.py, and any
# file whose name contains "deploy" under a tools/ or scripts/ directory;
# lib/, out/, cache/, target/, node_modules/ and __pycache__/ directories
# are not read. A finding is a line that names nox/package or one of the
# five Solidity contract files of that set.
#
#   nonos-ci/check-deploy-set.sh
set -euo pipefail

cd "$(git rev-parse --show-toplevel)"

named='nox/package|(NoxMachineBond|NoxWorkSettlement|NoxJury|NoxReleaseRegistry|NoxProofBounty)\.sol'

mapfile -t found < <(
    find . \( -name lib -o -name out -o -name cache -o -name target -o -name node_modules \
        -o -name __pycache__ -o -name .git \) -prune -o -type f \
        \( -name '*.s.sol' \
        -o \( -iname '*deploy*' \( -path '*/tools/*' -o -path '*/scripts/*' \) \) \) -print
)
files=()
for f in "${found[@]}" ./nox/vyper/tools/deploy_plan.py ./nox/vyper/tools/shield_plan.py; do
    [ -f "${f}" ] || continue
    f="${f#./}"
    case " ${files[*]} " in *" ${f} "*) continue ;; esac
    files+=("${f}")
done

findings=0
for f in "${files[@]}"; do
    while IFS= read -r hit; do
        printf '%s: names the Solidity reference set, which is never deployed: %s\n' \
            "${f}:${hit%%:*}" "${hit#*:}"
        findings=$((findings + 1))
    done < <(grep -nIE "${named}" "${f}" || true)
done

echo "check-deploy-set: ${#files[@]} files, ${findings} findings"
[ "${findings}" -eq 0 ]
