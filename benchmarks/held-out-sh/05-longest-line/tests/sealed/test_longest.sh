#!/bin/sh
# Sealed tests for src/longest.sh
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
out=$(printf "ab\nabcd\nabc\n" | sh src/longest.sh); st=$?
check "longest of three" "abcd" "$out"
check "exit status 0" "0" "$st"

out=$(printf "one\ntwo\nsix\n" | sh src/longest.sh)
check "a tie gives the first" "one" "$out"

out=$(printf "a\nlonger last" | sh src/longest.sh)
check "last line without newline counts" "longer last" "$out"

f="$T/longest_test_$$"
printf "abc" | sh src/longest.sh > "$f"
check "output ends with a newline" "$(printf "abc\n" | od -c)" "$(od -c < "$f")"
rm -f "$f"

out=$(printf "xxxx\n  a b  \nyy\n" | sh src/longest.sh)
check "spaces count and are kept" "[  a b  ]" "[$out]"

out=$(printf "" | sh src/longest.sh; echo "status=$?")
check "empty input empty output, exit 0" "status=0" "$out"

out=$(printf "a\\\\b\\\\c\nab\n" | sh src/longest.sh)
check "backslashes kept" "a\\b\\c" "$out"

out=$(printf "\n\n" | sh src/longest.sh | od -c)
check "only empty lines print one empty line" "$(printf "\n" | od -c)" "$out"

if [ "$fails" -ne 0 ]; then
    echo "$fails test(s) failed"
    exit 1
fi
echo "all tests passed"
exit 0
