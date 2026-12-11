#!/bin/sh
# Count ASCII vowels in the single argument.
if [ "$#" -ne 1 ]; then
    echo "usage: sh src/vowels.sh TEXT" >&2
    exit 2
fi
printf '%s' "$1" | tr -cd 'aeiouAEIOU' | wc -c | tr -d ' '
