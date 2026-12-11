#!/bin/sh
# Sealed tests for src/count.sh
fails=0
T=${TMPDIR:-/tmp}

check() {
    name=$1; expected=$2; actual=$3
    if [ "$expected" = "$actual" ]; then
        echo "ok - $name"
    else
        echo "FAIL - $name"
        echo "  expected: [$expected]"
        echo "  actual:   [$actual]"
        fails=$((fails + 1))
    fi
}
usage_case() {
    name=$1; shift
    errf="$T/count_err_$$"
    out=$(sh src/count.sh "$@" 2>"$errf"); st=$?
    err=$(cat "$errf"); rm -f "$errf"
    if [ "$st" -eq 2 ] && [ -z "$out" ] && printf "%s" "$err" | grep -qi usage; then
        echo "ok - $name"
    else
        echo "FAIL - $name (status=$st stdout=[$out] stderr=[$err])"
        fails=$((fails + 1))
    fi
}
out=$(sh src/count.sh l "hello world"); st=$?
check "letter" "3" "$out"
check "exit 0" "0" "$st"

out=$(sh src/count.sh a "Banana BANANA")
check "case matters" "3" "$out"

out=$(sh src/count.sh " " "a b  c")
check "space" "3" "$out"

out=$(sh src/count.sh . "a.b.c")
check "dot is only a dot" "2" "$out"

out=$(sh src/count.sh "*" "2*3*4 = x")
check "star is only a star" "2" "$out"

out=$(sh src/count.sh - "a-b--c")
check "dash" "3" "$out"

out=$(sh src/count.sh x "")
check "empty text" "0" "$out"

out=$(sh src/count.sh z "hello")
check "no match" "0" "$out"

usage_case "no args: usage on stderr, exit 2, no stdout"
usage_case "one arg: usage on stderr, exit 2, no stdout" a
usage_case "three args: usage on stderr, exit 2, no stdout" a b c
usage_case "two characters: usage on stderr, exit 2, no stdout" ab abab
usage_case "empty character: usage on stderr, exit 2, no stdout" "" abab

if [ "$fails" -ne 0 ]; then
    echo "$fails test(s) failed"
    exit 1
fi
echo "all tests passed"
exit 0
