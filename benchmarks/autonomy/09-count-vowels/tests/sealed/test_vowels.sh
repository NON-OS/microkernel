#!/bin/sh
# Sealed tests for src/vowels.sh
fails=0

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

out=$(sh src/vowels.sh "Hello World"); st=$?
check "hello world" "3" "$out"
check "exit 0" "0" "$st"

out=$(sh src/vowels.sh "AEIOU aeiou")
check "upper and lower case" "10" "$out"

out=$(sh src/vowels.sh "rhythm sky")
check "y is not a vowel" "0" "$out"

out=$(sh src/vowels.sh "")
check "empty argument" "0" "$out"

out=$(sh src/vowels.sh "Queueing, 123 -- *ooo*!")
check "punctuation and repeats" "8" "$out"

usage_case() {
    name=$1; shift
    T=${TMPDIR:-/tmp}
    errf="$T/vowels_err_$$"
    out=$(sh src/vowels.sh "$@" 2>"$errf"); st=$?
    err=$(cat "$errf"); rm -f "$errf"
    if [ "$st" -eq 2 ] && [ -z "$out" ] && printf '%s' "$err" | grep -qi usage; then
        echo "ok - $name"
    else
        echo "FAIL - $name (status=$st stdout=[$out] stderr=[$err])"
        fails=$((fails + 1))
    fi
}

usage_case "no args: usage on stderr, exit 2, no stdout"
usage_case "two args: usage on stderr, exit 2, no stdout" a b

if [ "$fails" -ne 0 ]; then
    echo "$fails test(s) failed"
    exit 1
fi
echo "all tests passed"
exit 0
