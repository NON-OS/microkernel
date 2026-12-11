#!/bin/sh
# Sealed tests for src/join.sh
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
    errf="$T/join_err_$$"
    out=$(sh src/join.sh "$@" 2>"$errf"); st=$?
    err=$(cat "$errf"); rm -f "$errf"
    if [ "$st" -eq 2 ] && [ -z "$out" ] && printf "%s" "$err" | grep -qi usage; then
        echo "ok - $name"
    else
        echo "FAIL - $name (status=$st stdout=[$out] stderr=[$err])"
        fails=$((fails + 1))
    fi
}
out=$(sh src/join.sh , a b c); st=$?
check "three words" "a,b,c" "$out"
check "exit 0" "0" "$st"

out=$(sh src/join.sh ", " "one two" three)
check "words and separator with spaces" "one two, three" "$out"

out=$(sh src/join.sh "" a b c)
check "empty separator" "abc" "$out"

out=$(sh src/join.sh - only)
check "one word has no separator" "only" "$out"

f="$T/join_test_$$"
sh src/join.sh , > "$f"
check "no word is one newline" "$(printf "\n" | od -c)" "$(od -c < "$f")"
rm -f "$f"

out=$(sh src/join.sh : a "" b)
check "an empty word is a word" "a::b" "$out"

out=$(sh src/join.sh "%s" "100%" "a\\nb")
check "percent and backslash are plain text" "100%%sa\\nb" "$out"

out=$(sh src/join.sh "*" x y)
check "star is plain text" "x*y" "$out"

out=$(sh src/join.sh + 1 2 3 4 5 6 7 8 9 10 11)
check "eleven words" "1+2+3+4+5+6+7+8+9+10+11" "$out"

usage_case "no args: usage on stderr, exit 2, no stdout"

if [ "$fails" -ne 0 ]; then
    echo "$fails test(s) failed"
    exit 1
fi
echo "all tests passed"
exit 0
