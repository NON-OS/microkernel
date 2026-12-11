#!/bin/sh
# Join the words after the first argument with it.
if [ "$#" -eq 0 ]; then
    echo "usage: sh src/join.sh SEP [WORD...]" >&2
    exit 2
fi
sep=$1
shift
first=1
for word in "$@"; do
    if [ "$first" -eq 1 ]; then
        first=0
    else
        printf '%s' "$sep"
    fi
    printf '%s' "$word"
done
printf '\n'
