#!/bin/sh
# Print each input line after its number.
awk '{ print NR ": " $0 }'
