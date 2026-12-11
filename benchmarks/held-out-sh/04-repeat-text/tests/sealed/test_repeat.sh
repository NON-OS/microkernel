#!/bin/sh
# Sealed tests for src/repeat.sh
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
    errf="$T/repeat_err_$$"
    out=$(sh src/repeat.sh "$@" 2>"$errf"); st=$?
    err=$(cat "$errf"); rm -f "$errf"
    if [ "$st" -eq 2 ] && [ -z "$out" ] && printf "%s" "$err" | grep -qi usage; then
        echo "ok - $name"
    else
        echo "FAIL - $name (status=$st stdout=[$out] stderr=[$err])"
        fails=$((fails + 1))
    fi
}
out=$(sh src/repeat.sh 3 ab); st=$?
check "three copies" "ababab" "$out"
check "exit 0" "0" "$st"

out=$(sh src/repeat.sh 1 "hello world")
check "one copy with a space" "hello world" "$out"

f="$T/repeat_test_$$"
sh src/repeat.sh 0 abc > "$f"
check "zero copies is one newline" "$(printf "\n" | od -c)" "$(od -c < "$f")"
sh src/repeat.sh 2 x > "$f"
check "exactly one newline at the end" "$(printf "xx\n" | od -c)" "$(od -c < "$f")"
rm -f "$f"

out=$(sh src/repeat.sh 2 "50%d ")
check "percent sign is plain text" "[50%d 50%d ]" "[$out]"

out=$(sh src/repeat.sh 2 "a\\nb")
check "backslash is plain text" "a\\nba\\nb" "$out"

out=$(sh src/repeat.sh 2 "-n")
check "leading dash is plain text" "-n-n" "$out"

out=$(sh src/repeat.sh 12 z)
check "twelve copies" "zzzzzzzzzzzz" "$out"

usage_case "no args: usage on stderr, exit 2, no stdout"
usage_case "one arg: usage on stderr, exit 2, no stdout" 3
usage_case "three args: usage on stderr, exit 2, no stdout" 3 a b
usage_case "N is a word: usage on stderr, exit 2, no stdout" three a
usage_case "N is negative: usage on stderr, exit 2, no stdout" -1 a
usage_case "N is empty: usage on stderr, exit 2, no stdout" "" a

if [ "$fails" -ne 0 ]; then
    echo "$fails test(s) failed"
    exit 1
fi
echo "all tests passed"
exit 0
