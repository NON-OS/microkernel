#!/bin/sh
# Sealed tests for src/reverse.sh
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

out=$(printf 'abc\n' | sh src/reverse.sh); st=$?
check "single line" "cba" "$out"
check "exit status 0" "0" "$st"

out=$(printf 'abc\nhello world\n' | sh src/reverse.sh)
check "multiple lines keep order" "cba
dlrow olleh" "$out"

out=$(printf 'ab\n\ncd\n' | sh src/reverse.sh)
check "empty line preserved" "ba

dc" "$out"

f="$T/reverse_test_$$"
printf 'no newline' | sh src/reverse.sh > "$f"
check "last line without newline gets one" "$(printf 'enilwen on\n' | od -c)" "$(od -c < "$f")"
rm -f "$f"

out=$(printf '' | sh src/reverse.sh; echo "status=$?")
check "empty input empty output, exit 0" "status=0" "$out"

out=$(printf 'a.b,c!  1 2\n' | sh src/reverse.sh)
check "punctuation and spaces" "2 1  !c,b.a" "$out"

if [ "$fails" -ne 0 ]; then
    echo "$fails test(s) failed"
    exit 1
fi
echo "all tests passed"
exit 0
