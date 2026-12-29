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
# the four shards of the build build every other capsule once. With times,
# the heavy capsules are dealt to different shards; and a recheck takes the
# flake's build of a program only when make's commands for it are the same
# for every target.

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
# The stubs name this bash by its path: the sandbox of the flake check has no
# /usr/bin/env, and a stub that cannot start reads as a capsule that does not
# build.
printf '#!%s\n' "${BASH}" | tee "${tmp}/bin/make" > "${tmp}/bin/nix"
cat >> "${tmp}/bin/make" <<'L'
elf="${*: -1}"
# make -n of a prebuilt: e1's commands are the same for every target, e2's
# name the target.
if [ "$1" = -n ]; then
    case "${elf}" in
        target/upstream-e1/*) echo "build e1 for x86_64" ;;
        target/upstream-e2/*) echo "build e2 for ${3#NONOS_USER_TARGET=}" ;;
    esac
    exit 0
fi
case "${elf}" in
    userland/capsule_e5/*|userland/capsule_c*) mkdir -p "$(dirname "${elf}")"; echo 243 > "${elf}" ;;
    *) exit 2 ;;
esac
L
chmod +x "${tmp}/bin/make"

# The flake's builds of e1 and e2, which the binary cache holds.
mkdir -p "${tmp}/tools/nix" "${tmp}/store/e1" "${tmp}/store/e2"
echo 62 > "${tmp}/store/e1/e1"; echo 62 > "${tmp}/store/e2/e2"
printf '[%s,%s]\n' '{"slug":"e1","dir":"userland/capsule_e1","bin":"e1","prebuilt":"target/upstream-e1/bin/e1"}' \
    '{"slug":"e2","dir":"userland/capsule_e2","bin":"e2","prebuilt":"target/upstream-e2/bin/e2"}' \
    > "${tmp}/tools/nix/capsules.json"
echo '[]' > "${tmp}/tools/nix/capsules-dev.json"
# The cache is only asked: a call that may build (no --max-jobs 0) fails.
cat >> "${tmp}/bin/nix" <<L
case " \$* " in *" --max-jobs 0 "*) ;; *) exit 3 ;; esac
case "\$2" in
    .#capsule-e1) echo "${tmp}/store/e1" ;;
    .#capsule-e2) echo "${tmp}/store/e2" ;;
    *) exit 1 ;;
esac
L
chmod +x "${tmp}/bin/nix"

fail() { echo "build_every_capsule_test: $*" >&2; exit 1; }
cd "${tmp}"
rechecked="" built="" recheck_out=""
for k in 1 2 3 4; do
    out="$(PATH="${tmp}/bin:${PATH}" bash nonos-ci/build-every-capsule.sh riscv64-nonos-user "${k}/4" --recheck 2>&1)" \
        && status=0 || status=$?
    lines="$(grep '^recheck: ' <<< "${out}" || true)"
    recheck_out+="${lines}"$'\n'
    [ "$(grep -c . <<< "${lines}")" -le 2 ] || fail "shard ${k}: more than its share of 7 excuses in 4: ${lines}"
    grep -q 'in [0-9]* s$' <<< "${lines:-x in 0 s}" || fail "shard ${k}: a recheck with no time: ${lines}"
    rechecked+="$(sed -n 's/^recheck: \(userland\/[a-z0-9_]*\) .*/\1/p' <<< "${lines}")"$'\n'
    # Each recheck is named before it starts, so a long one is not silent.
    [ "$(grep -c '^rechecking: userland/' <<< "${out}")" -eq "$(grep -c . <<< "${lines:-}")" ] \
        || fail "shard ${k}: a recheck not named before it starts: ${out}"
    if grep -q 'capsule_e5' <<< "${lines}"; then
        [ "${status}" -ne 0 ] || fail "shard ${k}: the stale capsule_e5 passed"
        grep -q '::error::userland/capsule_e5 builds' <<< "${out}" || fail "shard ${k}: capsule_e5 not named"
    else
        [ "${status}" -eq 0 ] || fail "shard ${k}: failed with no stale excuse: ${out}"
    fi
    grep -q "^build-every-capsule: rechecked [0-9]* of 7 excused capsules (shard ${k}/4; 1 --from-cache) in [0-9]* s$" <<< "${out}" \
        || fail "shard ${k}: no summary: ${out}"
    out="$(PATH="${tmp}/bin:${PATH}" bash nonos-ci/build-every-capsule.sh riscv64-nonos-user "${k}/4" 2>&1)" \
        || fail "shard ${k}: the build failed: ${out}"
    built+="$(sed -n 's/^built: \(userland\/[a-z0-9_]*\) (riscv64-nonos-user) in [0-9]* s$/\1/p' <<< "${out}")"$'\n'
done
# e1's program is the same for every target: no shard rechecks it, and no
# shard lays or builds its program. e2's commands name the target: a shard
# rechecks it, and make builds it as before.
! grep -q "^recheck: userland/capsule_e1 " <<< "${recheck_out}" || fail "a shard rechecked e1: ${recheck_out}"
[ ! -e target/upstream-e1/bin/e1 ] || fail "a shard laid the program of e1"
[ ! -e target/upstream-e2/bin/e2 ] || fail "e2 was laid, though its commands name the target"
grep -q "^recheck: userland/capsule_e2 .*still does not build in" <<< "${recheck_out}" \
    || fail "no shard rechecked e2 as before: ${recheck_out}"
# --from-cache rechecks e1 alone, from the flake build of its program.
out="$(NONOS_CACHE_WAIT_S=2 NONOS_CACHE_POLL_S=1 PATH="${tmp}/bin:${PATH}" \
    bash nonos-ci/build-every-capsule.sh riscv64-nonos-user --from-cache 2>&1)" \
    || fail "the recheck from the cache failed: ${out}"
[ "$(cat target/upstream-e1/bin/e1 2>/dev/null)" = 62 ] || fail "the flake build of e1 was not laid"
grep -q "^recheck: userland/capsule_e1 .*still does not build (the flake build" <<< "${out}" \
    || fail "the recheck of e1 does not say it took the flake build: ${out}"
[ "$(grep -c '^recheck: ' <<< "${out}")" -eq 1 ] || fail "--from-cache rechecked more than e1: ${out}"
grep -q "^build-every-capsule: rechecked 1 of the 1 excused capsules whose program the binary cache gives" <<< "${out}" \
    || fail "no summary of the recheck from the cache: ${out}"
rechecked+="userland/capsule_e1"$'\n'
rm -rf target/upstream-e1
# A cache that has not got the program yet: asked again until the wait is
# over, never built, and the excuse is not said rechecked.
mv "${tmp}/store/e1" "${tmp}/store/e1.late"
out="$(NONOS_CACHE_WAIT_S=2 NONOS_CACHE_POLL_S=1 PATH="${tmp}/bin:${PATH}" \
    bash nonos-ci/build-every-capsule.sh riscv64-nonos-user --from-cache 2>&1)" && fail "a late cache passed: ${out}"
grep -q "^rechecking: the flake build of e1 is not in the binary cache yet" <<< "${out}" || fail "no wait said: ${out}"
grep -q "::error::userland/capsule_e1: the flake build of its program was not in the binary cache after 2 s" <<< "${out}" \
    || fail "the late cache not named: ${out}"
grep -q "^build-every-capsule: rechecked 0 of the 1 " <<< "${out}" || fail "a late cache counted as rechecked: ${out}"
! grep -q "still does not build" <<< "${out}" || fail "a late cache gave a verdict: ${out}"
[ ! -e target/upstream-e1/bin/e1 ] || fail "a late cache laid a program"
mv "${tmp}/store/e1.late" "${tmp}/store/e1"

# With times, the heavy ones go to different shards, longest first: the
# three heaviest builds and the two heaviest rechecks share no shard, the
# heaviest of all, last in the list, has a shard to itself, and each capsule
# is still built or rechecked exactly once.
printf '%s\n' "# made up" "userland/capsule_c18 riscv64-nonos-user build 3000" \
    "userland/capsule_c1 riscv64-nonos-user build 900" \
    "userland/capsule_c5 riscv64-nonos-user build 800" "userland/capsule_c9 riscv64-nonos-user build 700" \
    "userland/capsule_e1 riscv64-nonos-user recheck 900" "userland/capsule_e5 riscv64-nonos-user recheck 800" \
    "userland/capsule_e2 aarch64-nonos-user recheck 5000" > nonos-ci/arch-reach/seconds.txt
timed_b="" timed_r=""
for k in 1 2 3 4; do
    out="$(PATH="${tmp}/bin:${PATH}" bash nonos-ci/build-every-capsule.sh riscv64-nonos-user "${k}/4" 2>&1)" \
        || fail "shard ${k}: the timed build failed: ${out}"
    b="$(sed -n 's/^built: \(userland\/[a-z0-9_]*\) .*/\1/p' <<< "${out}")"
    [ "$(grep -cE 'capsule_c(1|5|9)$' <<< "${b}")" -le 1 ] || fail "shard ${k}: two heavy builds: ${b}"
    ! grep -qx 'userland/capsule_c18' <<< "${b}" || [ "$(grep -c . <<< "${b}")" -eq 1 ] \
        || fail "shard ${k}: the heaviest build shares its shard: ${b}"
    timed_b+="${b}"$'\n'
    out="$(PATH="${tmp}/bin:${PATH}" bash nonos-ci/build-every-capsule.sh riscv64-nonos-user "${k}/4" --recheck 2>&1)" || true
    r="$(sed -n 's/^recheck: \(userland\/[a-z0-9_]*\) .*/\1/p' <<< "${out}")"
    [ "$(grep -cE 'capsule_e(1|5)$' <<< "${r}")" -le 1 ] || fail "shard ${k}: two heavy rechecks: ${r}"
    timed_r+="${r}"$'\n'
done
rm nonos-ci/arch-reach/seconds.txt
# The build and the recheck run in the same job, so they are dealt as one
# list: the heaviest build and the heaviest recheck are never one shard.
printf '%s\n' "userland/capsule_c18 riscv64-nonos-user build 3000" \
    "userland/capsule_e1 riscv64-nonos-user recheck 3000" > nonos-ci/arch-reach/seconds.txt
for k in 1 2 3 4; do
    b="$(PATH="${tmp}/bin:${PATH}" bash nonos-ci/build-every-capsule.sh riscv64-nonos-user "${k}/4" 2>&1 \
        | sed -n 's/^built: \(userland\/[a-z0-9_]*\) .*/\1/p')"
    r="$(PATH="${tmp}/bin:${PATH}" bash nonos-ci/build-every-capsule.sh riscv64-nonos-user "${k}/4" --recheck 2>&1 \
        | sed -n 's/^recheck: \(userland\/[a-z0-9_]*\) .*/\1/p')" || true
    ! { grep -qx 'userland/capsule_c18' <<< "${b}" && grep -qx 'userland/capsule_e1' <<< "${r}"; } \
        || fail "shard ${k}: the heaviest build and the heaviest recheck in one job"
done
rm nonos-ci/arch-reach/seconds.txt
want_e="$(printf 'userland/capsule_e%s\n' 1 2 3 4 5 6 7)"
# The shards recheck every excuse but e1, which is --from-cache alone.
[ "$(grep . <<< "${timed_r}" | sort)" = "$(grep -vx userland/capsule_e1 <<< "${want_e}")" ] \
    || fail "timed recheck, not each shared excuse once: ${timed_r}"
want_c="$(printf 'userland/capsule_c%s\n' $(seq 1 18) | sort)"
[ "$(grep . <<< "${rechecked}" | sort)" = "${want_e}" ] || fail "rechecked, not each excuse once: ${rechecked}"
[ "$(grep . <<< "${built}" | sort)" = "${want_c}" ] || fail "built, not each capsule once: ${built}"
[ "$(grep . <<< "${timed_b}" | sort)" = "${want_c}" ] || fail "timed build, not each capsule once: ${timed_b}"
# The lane runs the recheck in every shard, on that shard's share.
wf="${here}/../.github/workflows/ci-every-arch-capsules.yml"
grep -qF 'build-every-capsule.sh ${{ matrix.target }} ${{ matrix.shard }}/4 --recheck' "${wf}" \
    || fail "the lane does not recheck each shard's share"
! grep -q 'matrix.shard == 1' "${wf}" || fail "the recheck is held to shard 1"
# The rechecks from the binary cache run in a job of their own, every target,
# within a wait its job outlasts.
grep -qF 'build-every-capsule.sh ${{ matrix.target }} --from-cache' "${wf}" || fail "no job rechecks from the cache"
wait_s="$(sed -n 's/^ *NONOS_CACHE_WAIT_S: "\([0-9]*\)"$/\1/p' "${wf}")"
job_min="$(awk '/^  from-cache:/ {on = 1} on && /timeout-minutes:/ {print $2; exit}' "${wf}")"
[ -n "${wait_s}" ] && [ -n "${job_min}" ] && [ $((job_min * 60)) -gt "${wait_s}" ] \
    || fail "the job of the recheck from the cache ends before its wait (${job_min} min, ${wait_s} s)"
# The Linux userland is laid from the flake before any capsule is built.
lay="$(grep -n 'run: bash nonos-ci/lay-linux-userland.sh' "${wf}" | head -1 | cut -d: -f1)"
build="$(grep -n 'run: bash nonos-ci/build-every-capsule.sh' "${wf}" | head -1 | cut -d: -f1)"
[ -n "${lay}" ] && [ "${lay}" -lt "${build}" ] || fail "the lane builds before it lays the Linux userland"
grep -q 'bash nonos-ci/lay-linux-userland.sh' "${here}/lay-prebuilt.sh" || fail "lay-prebuilt lays its own copy"
echo "build_every_capsule_test: ok"
