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

# build-every-capsule.sh on a made-up tree: make, the capsule list and the
# machine check stubbed, so no capsule is compiled. The four shards of the
# recheck each recheck their share of the excused capsules, every excuse
# once between them, each with its time; a stale excuse fails its shard; and
# the four shards of the build build every other capsule once.

set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
tmp="$(mktemp -d)"
trap 'rm -rf "${tmp}"' EXIT
mkdir -p "${tmp}/nonos-ci/arch-reach" "${tmp}/bin"
cp "${here}/build-every-capsule.sh" "${tmp}/nonos-ci/"

# Twenty-five capsules; seven excused, of which capsule_e5 builds after all.
{
    echo "# made up"
    for n in 1 2 3 4 5 6 7; do
        printf 'userland/capsule_e%s riscv64-nonos-user\n    why\n' "${n}"
    done
} > "${tmp}/nonos-ci/arch-reach/capsules.txt"
# Each excused capsule is every fourth of the list, so a recheck sharded
# over the whole list would leave them all to shard 1.
cat > "${tmp}/nonos-ci/list-capsules.sh" <<'L'
c=0
for n in 1 2 3 4 5 6 7; do
    echo "e${n} userland/capsule_e${n} e${n}"
    [ "${n}" -eq 7 ] && break
    for _ in 1 2 3; do c=$((c + 1)); echo "c${c} userland/capsule_c${c} c${c}"; done
done
L
cat > "${tmp}/nonos-ci/elf-machine.py" <<'L'
import sys
sys.exit(0 if open(sys.argv[2]).read().strip() == sys.argv[1] else 1)
L
cat > "${tmp}/bin/make" <<'L'
#!/usr/bin/env bash
elf="${*: -1}"
case "${elf}" in
    userland/capsule_e5/*|userland/capsule_c*) mkdir -p "$(dirname "${elf}")"; echo 243 > "${elf}" ;;
    *) exit 2 ;;
esac
L
chmod +x "${tmp}/bin/make"

fail() { echo "build_every_capsule_test: $*" >&2; exit 1; }
cd "${tmp}"
rechecked="" built=""
for k in 1 2 3 4; do
    out="$(PATH="${tmp}/bin:${PATH}" bash nonos-ci/build-every-capsule.sh riscv64-nonos-user "${k}/4" --recheck 2>&1)" \
        && status=0 || status=$?
    lines="$(grep '^recheck: ' <<< "${out}" || true)"
    [ "$(grep -c . <<< "${lines}")" -le 2 ] || fail "shard ${k}: more than its share of 7 excuses in 4: ${lines}"
    grep -q 'in [0-9]* s$' <<< "${lines:-x in 0 s}" || fail "shard ${k}: a recheck with no time: ${lines}"
    rechecked+="$(sed -n 's/^recheck: \(userland\/[a-z0-9_]*\) .*/\1/p' <<< "${lines}")"$'\n'
    if grep -q 'capsule_e5' <<< "${lines}"; then
        [ "${status}" -ne 0 ] || fail "shard ${k}: the stale capsule_e5 passed"
        grep -q '::error::userland/capsule_e5 builds' <<< "${out}" || fail "shard ${k}: capsule_e5 not named"
    else
        [ "${status}" -eq 0 ] || fail "shard ${k}: failed with no stale excuse: ${out}"
    fi
    grep -q "^build-every-capsule: rechecked [0-9]* of 7 excused capsules (shard ${k}/4) in [0-9]* s$" <<< "${out}" \
        || fail "shard ${k}: no summary: ${out}"
    out="$(PATH="${tmp}/bin:${PATH}" bash nonos-ci/build-every-capsule.sh riscv64-nonos-user "${k}/4" 2>&1)" \
        || fail "shard ${k}: the build failed: ${out}"
    built+="$(sed -n 's/^built: \(userland\/[a-z0-9_]*\) (riscv64-nonos-user) in [0-9]* s$/\1/p' <<< "${out}")"$'\n'
done
want_e="$(printf 'userland/capsule_e%s\n' 1 2 3 4 5 6 7)"
want_c="$(printf 'userland/capsule_c%s\n' $(seq 1 18) | sort)"
[ "$(grep . <<< "${rechecked}" | sort)" = "${want_e}" ] || fail "rechecked, not each excuse once: ${rechecked}"
[ "$(grep . <<< "${built}" | sort)" = "${want_c}" ] || fail "built, not each capsule once: ${built}"
# The lane runs the recheck in every shard, on that shard's share.
wf="${here}/../.github/workflows/ci-every-arch-capsules.yml"
grep -qF 'build-every-capsule.sh ${{ matrix.target }} ${{ matrix.shard }}/4 --recheck' "${wf}" \
    || fail "the lane does not recheck each shard's share"
! grep -q 'matrix.shard == 1' "${wf}" || fail "the recheck is held to shard 1"
# The Linux userland is laid from the flake before any capsule is built.
lay="$(grep -n 'run: bash nonos-ci/lay-linux-userland.sh' "${wf}" | cut -d: -f1)"
build="$(grep -n 'run: bash nonos-ci/build-every-capsule.sh' "${wf}" | head -1 | cut -d: -f1)"
[ -n "${lay}" ] && [ "${lay}" -lt "${build}" ] || fail "the lane builds before it lays the Linux userland"
grep -q 'bash nonos-ci/lay-linux-userland.sh' "${here}/lay-prebuilt.sh" || fail "lay-prebuilt lays its own copy"
echo "build_every_capsule_test: ok"
