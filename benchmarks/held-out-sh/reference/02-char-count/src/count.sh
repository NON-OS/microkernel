#!/bin/sh
# Count the occurrences of one character in a text.
if [ "$#" -ne 2 ] || [ "${#1}" -ne 1 ]; then
    echo "usage: sh src/count.sh CHAR TEXT" >&2
    exit 2
fi
printf '%s' "$2" | awk -v c="$1" 'BEGIN { RS = "\001" } {
    n = 0
    for (i = 1; i <= length($0); i++) if (substr($0, i, 1) == c) n++
    total += n
} END { print total + 0 }'
