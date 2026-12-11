#!/bin/sh
# Sealed tests for src/number.sh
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
out=$(printf "alpha\nbeta\n" | sh src/number.sh); st=$?
check "two lines" "1: alpha
2: beta" "$out"
check "exit status 0" "0" "$st"

out=$(printf "a\n\nb\n" | sh src/number.sh)
check "empty line is numbered" "1: a
2: 
3: b" "$out"

f="$T/number_test_$$"
printf "one\ntwo" | sh src/number.sh > "$f"
check "last line without newline is kept and ended" "$(printf "1: one\n2: two\n" | od -c)" "$(od -c < "$f")"
rm -f "$f"

out=$(printf "  two spaces\n" | sh src/number.sh)
check "leading spaces kept" "1:   two spaces" "$out"

out=$(printf "a\\\\tb\\\\\n" | sh src/number.sh)
check "backslashes kept" "1: a\\tb\\" "$out"

out=$(printf "" | sh src/number.sh; echo "status=$?")
check "empty input empty output, exit 0" "status=0" "$out"

out=$(printf "x\n%.0s" 1 2 3 4 5 6 7 8 9 10 11 12 | sh src/number.sh | tail -n 1)
check "twelfth line" "12: x" "$out"

if [ "$fails" -ne 0 ]; then
    echo "$fails test(s) failed"
    exit 1
fi
echo "all tests passed"
exit 0
