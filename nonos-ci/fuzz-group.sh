#!/usr/bin/env bash
# Run the fuzz targets of one job of the plan, one after another.
#
# The plan (nonos-ci/fuzz_targets.py) packs the targets into jobs, as a
# matrix holds at most 256. Each target runs through fuzz-run.sh over its own
# corpus, and leaves its own log, summary and crash inputs, copied under
# fuzz-out/artifacts/<slug>/ for the job's artifact. A target that crashes or
# fails to build does not stop the rest: the job runs every target, names
# each that failed, and fails at the end if any did.
#
# Usage: fuzz-group.sh <targets JSON> [minutes for every target]

set -uo pipefail
cd "$(dirname "$0")/.."

targets="${1:?usage: fuzz-group.sh <targets JSON> [minutes]}"
override="${2:-}"
case "${override}" in ''|*[!0-9]*) [ -z "${override}" ] || { echo "fuzz-group: minutes must be digits" >&2; exit 2; } ;; esac

mapfile -t rows < <(printf '%s' "${targets}" | python3 -c '
import json, sys
for t in json.load(sys.stdin):
    print(t["crate"], t["target"], t["minutes"], "true" if t["seed"] else "false", t["slug"])
') || { echo "fuzz-group: the targets are not the plan's JSON" >&2; exit 2; }
[ "${#rows[@]}" -gt 0 ] || { echo "fuzz-group: no target in this job" >&2; exit 2; }

failed=()
for row in "${rows[@]}"; do
    read -r crate target minutes seed slug <<< "${row}"
    echo "::group::${crate} ${target}"
    if ! bash nonos-ci/fuzz-run.sh "${crate}" "${target}" "${override:-${minutes}}" "${seed}"; then
        failed+=("${crate} ${target}")
    fi
    if [ -d "${crate}/fuzz/artifacts/${target}" ]; then
        mkdir -p "fuzz-out/artifacts/${slug}"
        cp -r "${crate}/fuzz/artifacts/${target}/." "fuzz-out/artifacts/${slug}/"
    fi
    echo "::endgroup::"
done

echo "fuzz-group: $(( ${#rows[@]} - ${#failed[@]} )) of ${#rows[@]} targets ran clean"
if [ "${#failed[@]}" -gt 0 ]; then
    printf 'fuzz-group: failed: %s\n' "${failed[@]}"
    exit 1
fi
