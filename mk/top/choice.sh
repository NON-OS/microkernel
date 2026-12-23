#!/bin/sh
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# choice.sh FILE: say what in a saved choice of make menu is no plain setting,
# or nothing when make may include it. make runs what an included file says, so
# a file from somebody else is read here first: every line is blank, a comment,
# or one of the names below with a value of letters, digits and . _ , / ~ + -.
# Only POSIX tools, for the make and the shell of macOS too.
LC_ALL=C
export LC_ALL

several='NONOS_CUSTOM_SLUGS|NONOS_DEV_FEATURES'
one='NONOS_PROFILE|NONOS_CUSTOM_FEATURES|NONOS_ATTEST|NONOS_STARK_KERNEL_ATTEST|NONOS_ROLLBACK_INDEX|BOOTLOADER_POLICY'
boot='SMP|IOMMU|GPU|MEM|TPM|NET|CAPTURE|DATA|BLANK|SCREEN|PACKAGE_DRIVE|MODEL_DRIVE'
is=' *[:?]?= *'
word='[A-Za-z0-9./~][A-Za-z0-9._,/~+-]*'

[ -r "$1" ] || { echo "it cannot be read"; exit 0; }
# A tab, a carriage return, a NUL and the backslash that joins two lines.
odd=$(tr -d '\012\040-\133\135-\176\200-\377' <"$1" | wc -c)
[ "$odd" -eq 0 ] || { echo "it holds a tab, a backslash or a control character"; exit 0; }
grep -a -n -v -E -e '^ *$' -e '^#' -e "^($several)$is($word *)*\$" -e "^($one|NONOS_BOOT_($boot))$is($word)? *\$" \
    -e "^NONOS_NAME$is[A-Za-z0-9 ._-]*\$" "$1" | sed -n '1s/:.*//p' | sed 's/.*/line & is no plain setting/'
