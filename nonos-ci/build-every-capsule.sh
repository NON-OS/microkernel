#!/usr/bin/env bash
# Build every NONOS capsule make knows for one user target, through make's
# own rule, and check each ELF is for that target's machine. A capsule that
# cannot build for the target has a row in nonos-ci/arch-reach/capsules.txt
# saying why, and is left out; arch_reach_proofs holds that file's shape.
#
# Usage: build-every-capsule.sh <user target> [<shard>/<shards>] [--recheck | --from-cache]
#   <shard>/<shards>  build only this shard's share of the capsules (1-based)
#   --recheck         build only the excused capsules, and fail on any that
#                     builds: its row is stale and must go. The shards split
#                     the excused capsules among them, so the four shards of
#                     the lane recheck each excuse once between them, all
#                     but those --from-cache rechecks
#   --from-cache      recheck the excused capsules whose program make builds
#                     by the same commands for every target (a
#                     target/upstream-* prebuilt made for x86_64 alone), each
#                     from the flake build of that program, waited for in
#                     the binary cache up to NONOS_CACHE_WAIT_S (default 7200)
#                     and never built here: one not there by then fails by
#                     name, not rechecked. No shard.
#
# The shares: the capsules of the build and the excused ones of the recheck
# are dealt out together, longest first, each to the shard with the least
# time so far over both steps, by the seconds nonos-ci/arch-reach/seconds.txt
# lists (DEFAULT_SECONDS for one it does not), so no shard draws the heavy
# ones together and no shard draws the longest build share and the longest
# recheck at once: the two steps run in the same job, within its time. Each
# capsule built or rechecked says how many seconds it took, the figures that
# file holds.
#
# A recheck of a capsule whose program make builds by the same commands for
# every target (a target/upstream-* prebuilt made for x86_64 alone) takes
# the flake build of that program from the binary cache, instead of
# building it again for up to an hour: the commands are the same, so the
# program is, and the machine check gives the verdict it would. Those
# rechecks are --from-cache alone, in a job of their own, which waits for
# the flake jobs to push the program: a shard never builds such a program,
# and a recheck that found no program in the cache is never said done.
#
# Each capsule's own target directory is removed once its ELF is checked,
# so the lane fits a runner's disk.

set -euo pipefail

repo_root="$(cd "$(dirname "$0")/.." && pwd)"
cd "${repo_root}"

target="${1:?usage: build-every-capsule.sh <user target> [k/n] [--recheck]}"
shard="1/1" recheck=0 from_cache=0
for arg in "${@:2}"; do
    case "${arg}" in
        --recheck) recheck=1 ;;
        --from-cache) recheck=1 from_cache=1 ;;
        */*) shard="${arg}" ;;
        *) echo "build-every-capsule: unknown argument ${arg}" >&2; exit 2 ;;
    esac
done
case "${target}" in
    x86_64-nonos-user) machine=62 ;;     # EM_X86_64
    aarch64-nonos-user) machine=183 ;;   # EM_AARCH64
    riscv64-nonos-user) machine=243 ;;   # EM_RISCV
    *) echo "build-every-capsule: unknown user target ${target}" >&2; exit 2 ;;
esac
k="${shard%/*}" n="${shard#*/}"
[[ "${k}" =~ ^[0-9]+$ && "${n}" =~ ^[0-9]+$ && "${k}" -ge 1 && "${k}" -le "${n}" ]] \
    || { echo "build-every-capsule: bad shard ${shard}" >&2; exit 2; }

export NONOS_IN_FLAKE="${NONOS_IN_FLAKE:-1}"
DEFAULT_SECONDS=20

# The capsule directories this shard takes for `step` (build or
# recheck), from the lines "STEP DIR" of both steps on stdin: longest first
# by seconds.txt, equal times in list order, each to the shard with the
# least time so far over both steps, the lowest on a tie.
share() {
    awk -v t="${target}" -v step="$1" -v k="${k}" -v n="${n}" -v def="${DEFAULT_SECONDS}" -v f="${seconds}" '
        BEGIN {
            while ((getline line < f) > 0) {
                c = split(line, a, " ")
                if (line !~ /^#/ && c == 4 && a[2] == t) secs[a[3] " " a[1]] = a[4]
            }
        }
        NF { m++; kind[m] = $1; dir[m] = $2; w[m] = ($1 " " $2 in secs) ? secs[$1 " " $2] : def; at[m] = m }
        END {
            for (i = 2; i <= m; i++)
                for (j = i; j > 1 && w[at[j - 1]] < w[at[j]]; j--) { x = at[j]; at[j] = at[j - 1]; at[j - 1] = x }
            for (s = 1; s <= n; s++) load[s] = 0
            for (i = 1; i <= m; i++) {
                best = 1
                for (s = 2; s <= n; s++) if (load[s] < load[best]) best = s
                load[best] += w[at[i]]
                if (best == k && kind[at[i]] == step) print dir[at[i]]
            }
        }'
}
seconds=nonos-ci/arch-reach/seconds.txt
[ -f "${seconds}" ] || seconds=/dev/null

# Whether `dir` is a capsule whose program make builds by the very same
# commands for this target as for x86_64, a target/upstream-* prebuilt not
# yet laid; its slug, prebuilt and bin on stdout when it is.
same_everywhere() {
    local dir="$1" slug="" prebuilt="" bin="" for_target for_x86
    read -r slug prebuilt bin <<< "$(python3 - "${dir}" <<'PY'
import json, sys
for f in ("tools/nix/capsules.json", "tools/nix/capsules-dev.json"):
    for e in json.load(open(f)):
        if e.get("dir") == sys.argv[1] and (e.get("prebuilt") or "").startswith("target/upstream-"):
            print(e["slug"], e["prebuilt"], e["bin"])
            sys.exit(0)
PY
)" || true
    [ -n "${prebuilt}" ] && [ ! -e "${prebuilt}" ] || return 1
    for_target="$(make -n --no-print-directory NONOS_USER_TARGET="${target}" "${prebuilt}" 2>&1)" || return 1
    for_x86="$(make -n --no-print-directory NONOS_USER_TARGET=x86_64-nonos-user "${prebuilt}" 2>&1)" || return 1
    [ "${for_target}" = "${for_x86}" ] || return 1
    echo "${slug} ${prebuilt} ${bin}"
}

# The prebuilt of such a capsule laid from the flake build, asked of the
# binary cache alone (--max-jobs 0: nothing is built here) every
# NONOS_CACHE_POLL_S until NONOS_CACHE_WAIT_S have passed; 1 when it never
# came.
lay_from_cache() {
    local slug="$1" prebuilt="$2" bin="$3" out began="${SECONDS}"
    local wait="${NONOS_CACHE_WAIT_S:-7200}" poll="${NONOS_CACHE_POLL_S:-60}"
    while :; do
        out="$(nix build ".#capsule-${slug}" --no-link --print-out-paths --max-jobs 0 2>/dev/null)" || out=""
        [ -n "${out}" ] && [ -f "${out}/${bin}" ] && break
        [ $((SECONDS - began)) -lt "${wait}" ] || return 1
        echo "rechecking: the flake build of ${slug} is not in the binary cache yet; asked again in ${poll} s"
        sleep "${poll}"
    done
    mkdir -p "$(dirname "${prebuilt}")"
    cp "${out}/${bin}" "${prebuilt}"
    chmod u+w,+x "${prebuilt}"
    touch "${prebuilt}"
}
excused="$(awk -v t="${target}" '/^[^#[:space:]]/ && index("," $2 ",", "," t ",") { print $1 }' \
    nonos-ci/arch-reach/capsules.txt)"

known="$(bash nonos-ci/list-capsules.sh "${target}")"
[ -n "${known}" ] || { echo "build-every-capsule: make builds nothing for ${target}" >&2; exit 1; }

# A recheck takes the excused capsules; a build, all the others: dealt as
# one list.
dirs="$(awk '{print $2}' <<< "${known}")"
all_excused="$(grep -xF "${excused:-/}" <<< "${dirs}" || true)"
# The excused capsules --from-cache rechecks, and the rest the shards share.
cached=() shared=""
while read -r dir; do
    [ -n "${dir}" ] || continue
    if same="$(same_everywhere "${dir}")"; then cached+=("${dir} ${same}"); else shared+="${dir}"$'\n'; fi
done <<< "${all_excused}"
to_build="$(grep -vxF "${excused:-/}" <<< "${dirs}" || true)"
dealt="$(sed -n 's/^./recheck &/p' <<< "${shared}"; sed -n 's/^./build &/p' <<< "${to_build}")"
if [ "${from_cache}" -eq 1 ]; then
    mine_recheck="$(printf '%s\n' "${cached[@]%% *}")"
else
    mine_recheck="$(share recheck <<< "${dealt}")"
fi
mine_build="$(share build <<< "${dealt}")"
built=0 rechecked=0 bad=() stale=() e=0
while read -r _ dir bin; do
    if grep -qxF "${dir}" <<< "${all_excused}"; then
        e=$((e + 1))
        grep -qxF "${dir}" <<< "${mine_recheck}" || continue
        if [ "${recheck}" -eq 0 ]; then
            echo "excused: ${dir} (${target})"
            continue
        fi
    else
        [ "${recheck}" -eq 0 ] || continue
        grep -qxF "${dir}" <<< "${mine_build}" || continue
    fi
    # The ELF itself, make's own rule for it: signing and attesting it is
    # the image's business, and that chain is x86_64's alone today.
    elf="${dir}/target/${target}/release/${bin}"
    began="${SECONDS}"
    if [ "${recheck}" -eq 1 ]; then
        # Stale only when it builds an ELF for this machine: the Go capsules
        # build, but as amd64 binaries, which is not a port.
        echo "rechecking: ${dir} (${target})"
        how=""
        if [ "${from_cache}" -eq 1 ]; then
            read -r _ slug prebuilt pbin <<< "$(printf '%s\n' "${cached[@]}" | grep "^${dir} ")"
            if ! lay_from_cache "${slug}" "${prebuilt}" "${pbin}"; then
                bad+=("${dir}: the flake build of its program was not in the binary cache after ${NONOS_CACHE_WAIT_S:-7200} s, and is never built here: not rechecked")
                echo "recheck: ${dir} (${target}) not rechecked: no flake build of its program in $((SECONDS - began)) s"
                continue
            fi
            how=" (the flake build of its program, the same for every target)"
        fi
        rechecked=$((rechecked + 1))
        if make --no-print-directory NONOS_USER_TARGET="${target}" "${elf}" \
            < /dev/null > /dev/null 2>&1 \
            && python3 nonos-ci/elf-machine.py "${machine}" "${elf}" > /dev/null; then
            stale+=("${dir}")
            said="builds${how}"
        else
            said="still does not build${how}"
        fi
        echo "recheck: ${dir} (${target}) ${said} in $((SECONDS - began)) s"
    elif ! make --no-print-directory NONOS_USER_TARGET="${target}" "${elf}" < /dev/null; then
        bad+=("${dir}: the build failed")
        echo "built: ${dir} (${target}) failed in $((SECONDS - began)) s"
    elif why="$(python3 nonos-ci/elf-machine.py "${machine}" "${elf}")"; then
        built=$((built + 1))
        echo "built: ${dir} (${target}) in $((SECONDS - began)) s"
    else
        bad+=("${why}")
        echo "built: ${dir} (${target}) not for machine ${machine}, in $((SECONDS - began)) s"
    fi
    rm -rf "${dir}/target"
done <<< "${known}"

for line in "${bad[@]}"; do echo "::error::${line}"; done
for dir in "${stale[@]}"; do
    echo "::error::${dir} builds for ${target}: drop its row in nonos-ci/arch-reach/capsules.txt"
done
if [ "${from_cache}" -eq 1 ]; then
    echo "build-every-capsule: rechecked ${rechecked} of the ${#cached[@]} excused capsules whose program the binary cache gives in ${SECONDS} s"
elif [ "${recheck}" -eq 1 ]; then
    echo "build-every-capsule: rechecked ${rechecked} of ${e} excused capsules (shard ${shard}; ${#cached[@]} --from-cache) in ${SECONDS} s"
else
    echo "build-every-capsule: ${built} capsules are ELFs for machine ${machine} (shard ${shard}) in ${SECONDS} s"
fi
[ "${#bad[@]}" -eq 0 ] && [ "${#stale[@]}" -eq 0 ]
