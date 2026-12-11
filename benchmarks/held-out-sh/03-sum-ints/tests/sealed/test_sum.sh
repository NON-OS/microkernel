#!/bin/sh
# Sealed tests for src/sum.sh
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
out=$(printf "3\n-5\n10\n" | sh src/sum.sh); st=$?
check "three integers" "8" "$out"
check "exit status 0" "0" "$st"

out=$(printf "1\n2\n3" | sh src/sum.sh)
check "last line without newline counts" "6" "$out"

out=$(printf "  7 \n\n   \n5\n" | sh src/sum.sh)
check "spaces ignored, blank lines skipped" "12" "$out"

out=$(printf "" | sh src/sum.sh; echo "status=$?")
check "empty input prints 0, exit 0" "0
status=0" "$out"

out=$(printf "%s\n" -4 -6 | sh src/sum.sh)
check "negative sum" "-10" "$out"

out=$(printf "1000000\n2000000\n" | sh src/sum.sh)
check "large values" "3000000" "$out"

bad_case() {
    name=$1; input=$2
    errf="$T/sum_err_$$"
    out=$(printf "%s" "$input" | sh src/sum.sh 2>"$errf"); st=$?
    err=$(cat "$errf"); rm -f "$errf"
    if [ "$st" -eq 1 ] && [ -z "$out" ] && printf "%s" "$err" | grep -qi invalid; then
        echo "ok - $name"
    else
        echo "FAIL - $name (status=$st stdout=[$out] stderr=[$err])"
        fails=$((fails + 1))
    fi
}
bad_case "a word is invalid" "1
two
3
"
bad_case "a decimal is invalid" "1.5
"
bad_case "two numbers on a line are invalid" "1 2
"
bad_case "a lone minus is invalid" "-
"

if [ "$fails" -ne 0 ]; then
    echo "$fails test(s) failed"
    exit 1
fi
echo "all tests passed"
exit 0
