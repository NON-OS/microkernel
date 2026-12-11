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
# The test262 suite as a packages drive for a development image (O-R6):
# OUT/drive from build.sh, packed by tools/nonos-drive-pack and signed with
# the throwaway keys tools/nonos-dev-image made for that image alone, so the
# development kernel mounts it at /pkg. Never a release key: a key outside
# the copy is refused, as tools/nonos_dev_drive.py refuses one.
#
#   userland/nonos_js/test262/drive.sh OUT IMAGE
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/../../.." && pwd)"
OUT="$(cd "${1:?OUT}" && pwd)"
IMAGE="${2:?IMAGE}"
TREE="$ROOT/target/dev/tree"
[ -d "$OUT/drive/test262/test" ] || { echo "drive.sh: no $OUT/drive; run build.sh $OUT first" >&2; exit 1; }
for seed in nonos_trust_anchor_ed25519.seed nonos_trust_anchor_mldsa65.seed; do
	key="$(realpath "$TREE/.keys/$seed")"
	case "$key" in "$(realpath "$TREE")"/*) ;; *) echo "drive.sh: $key is outside the copy" >&2; exit 1 ;; esac
done
PACKER="$TREE/tools/nonos-drive-pack"
cargo build -q --release --manifest-path "$PACKER/Cargo.toml" --target-dir "$PACKER/target"
"$PACKER/target/release/nonos-drive-pack" "$OUT/drive" "$IMAGE" --label "test262 d5e73fc8" --serial 1 \
	--sign-ed25519 "$TREE/.keys/nonos_trust_anchor_ed25519.seed" \
	--sign-mldsa65 "$TREE/.keys/nonos_trust_anchor_mldsa65.seed"
echo "drive.sh: $IMAGE"
