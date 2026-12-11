#!/usr/bin/env bash
# The emulated hardware matrix (tools/hwmatrix): boot the selftest image under
# QEMU once per row, write one result record per row under
# docs/hardware/evidence/hwmatrix, and regenerate docs/hardware/emulated-matrix.md
# from those records. Builds the image first unless HWMATRIX_IMAGE names one.
#
# Usage: hwmatrix.sh [--plan] [ROW ...]
#   --plan   what this runner would do with each row, booting nothing
# The exit status is the number of rows that booted and failed, or 2 when the
# image or the page cannot be made.

set -euo pipefail
cd "$(dirname "$0")/.."

if [ "${1:-}" = "--plan" ]; then
    shift
    exec env PYTHONPATH=tools python3 -m hwmatrix --plan "$@"
fi
image="${HWMATRIX_IMAGE:-target/dev/tree/target/release/selftest-dev/nonos.img}"
if [ -z "${HWMATRIX_IMAGE:-}" ]; then
    python3 tools/nonos-dev-image --profile selftest --offline || exit 2
fi
[ -f "${image}" ] || { echo "hwmatrix: no image at ${image}" >&2; exit 2; }
failed=0
PYTHONPATH=tools python3 -m hwmatrix --image "${image}" "$@" || failed=$?
PYTHONPATH=tools python3 -m hwmatrix --render || exit 2
exit "${failed}"
