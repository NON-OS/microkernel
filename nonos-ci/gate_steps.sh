# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The steps of nonos-ci/local-checks.sh, side by side. `step NAME COMMAND...`
# starts the command as a job of its own and returns; `steps_finish` waits
# for every job, prints each result in the order the steps were named, and
# sets fail=1 unless every step left an exit status of 0. A step that dies
# before it leaves one fails too. Each step keeps its whole output in its
# own file, so two never interleave; a failure shows its last 12 lines, as
# before. Sourced, never run.

steps_dir="$(mktemp -d)"
steps_names=()
trap 'kill $(jobs -p) 2> /dev/null; rm -rf "$steps_dir"' EXIT

step() { # NAME COMMAND...
    local n="${#steps_names[@]}"
    steps_names+=("$1")
    shift
    (
        rc=0 start=$SECONDS
        "$@" > "$steps_dir/$n.out" 2>&1 || rc=$?
        echo $((SECONDS - start)) > "$steps_dir/$n.took"
        echo "$rc" > "$steps_dir/$n.rc"
    ) &
}

steps_finish() {
    local n rc
    wait
    for n in "${!steps_names[@]}"; do
        rc="$(cat "$steps_dir/$n.rc" 2> /dev/null)"
        if [ "$rc" = 0 ]; then
            echo "local-checks: ok   ${steps_names[$n]}"
            grep '^unit-check: note' "$steps_dir/$n.out" | sed 's/^/    /'
        else
            if [ -n "$rc" ]; then rc="exit $rc"; else rc="left no exit status"; fi
            echo "local-checks: FAIL ${steps_names[$n]} ($rc)"
            tail -n 12 "$steps_dir/$n.out" 2> /dev/null | sed 's/^/    /'
            fail=1
        fi
    done
    steps_took
}

# One line of where the time went, the slowest step first: the run takes as
# long as its slowest step, so that is the one to make faster.
steps_took() {
    local n
    for n in "${!steps_names[@]}"; do
        echo "$(cat "$steps_dir/$n.took" 2> /dev/null || echo "?") ${steps_names[$n]}"
    done | sort -k1,1nr | awk '{ s = $1; $1 = ""; out = out (NR > 1 ? "," : "") $0 " " s " s" }
        END { print "local-checks: time" out }'
}
