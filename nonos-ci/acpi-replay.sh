#!/usr/bin/env bash
# The real-world firmware replay over the whole corpus (docs/hardware/corpus.md):
# fetch github.com/linuxhw/ACPI at the pinned commit, read every machine
# acpidump back to table bytes (tools/acpi_corpus), and replay each table into
# the kernel decoders and nonos_aml (userland/acpi_replay_proofs), then every
# prefix of every fixed table. `cargo test` in the crate covers the committed
# subset without the network; this lane covers every machine.
#
# Usage: acpi-replay.sh [SOURCE-CHECKOUT]
# Exit 0 when nothing panicked, 1 when anything did, 2 when the corpus could
# not be fetched or read.

set -euo pipefail
cd "$(dirname "$0")/.."

repo=https://github.com/linuxhw/ACPI
commit=d6d30c6ef6f45506567f25a302c64f009d8f5f4e
src="${1:-target/acpi-source}"
out=target/acpi-corpus

if [ ! -d "${src}/.git" ]; then
    git init -q "${src}"
    git -C "${src}" fetch -q --depth 1 "${repo}" "${commit}" || { echo "acpi-replay: cannot fetch ${repo}" >&2; exit 2; }
    git -C "${src}" checkout -q FETCH_HEAD
fi
[ "$(git -C "${src}" rev-parse HEAD)" = "${commit}" ] || { echo "acpi-replay: ${src} is not ${commit}" >&2; exit 2; }
rm -rf "${out}"
(cd tools && python3 -m acpi_corpus "../${src}" "../${out}") || exit 2
(cd tools && python3 -m acpi_corpus --check "../${out}") || exit 2
(cd userland/acpi_replay_proofs && cargo build --release --quiet --locked) || exit 2
userland/acpi_replay_proofs/target/release/acpi-replay "${out}" target/acpi-replay.tsv
