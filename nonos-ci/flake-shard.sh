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

# One shard of the flake checks of SYSTEM, for verify.yml (Linux) and long.yml (macOS):
#   SHARD=I SHARDS=N bash nonos-ci/flake-shard.sh SYSTEM
#   SHARDS=N bash nonos-ci/flake-shard.sh SYSTEM --cover
# --cover builds nothing: it prints every shard's checks and fails unless
# each check of SYSTEM is in exactly one shard.
# Every check of the flake lands in exactly one of the N shards; which one
# follows the minutes it took to build in CI (tools/nonos_ci_shards), a check
# the weights do not name counting as a short one. Written for the bash 3.2
# of macOS as well: no mapfile.
set -euo pipefail

system=${1:?usage: SHARD=I SHARDS=N nonos-ci/flake-shard.sh SYSTEM [--cover]}
root=$(cd "$(dirname "$0")/.." && pwd)
tmp=${RUNNER_TEMP:-${TMPDIR:-/tmp}}

nix eval --json "$root#checks.${system}" --apply builtins.attrNames > "$tmp/checks-${system}.json"
if [ "${2:-}" = --cover ]; then
	: "${SHARDS:?}"
	cd "$root/tools" && exec python3 -m nonos_ci_shards cover \
		--weights "nonos_ci_shards/weights-${system}.json" --shards "$SHARDS" "$tmp/checks-${system}.json"
fi
: "${SHARD:?}" "${SHARDS:?}"
names=()
while IFS= read -r name; do
	names+=("$name")
done < <(cd "$root/tools" && python3 -m nonos_ci_shards plan --loads \
	--weights "nonos_ci_shards/weights-${system}.json" --shards "$SHARDS" --shard "$SHARD" "$tmp/checks-${system}.json")
if [ "${#names[@]}" -eq 0 ]; then
	echo "shard ${SHARD} of ${SHARDS}: no check falls here"
	exit 0
fi
printf '%s\n' "${names[@]}"
nix build -L --keep-going --no-link "${names[@]/#/$root#checks.${system}.}"
