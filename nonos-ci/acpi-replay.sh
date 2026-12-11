#!/usr/bin/env bash
# The real-world firmware replay over the whole corpus (docs/hardware/corpus.md):
# fetch github.com/linuxhw/ACPI at the pinned commit, read every machine
# acpidump back to table bytes (tools/acpi_corpus), and replay each table into
# the kernel decoders and nonos_aml (userland/acpi_replay_proofs), then every
# prefix of every fixed table. Then the same machines' lspci reports from
# github.com/linuxhw/LsPCI, at its pinned commit, through the device matcher.
# `cargo test` in the crate covers the committed subset without the network;
# this lane covers every machine.
#
# Usage: acpi-replay.sh
# Exit 0 when nothing panicked, 1 when anything did, 2 when the corpus could
# not be fetched or read.

set -euo pipefail
cd "$(dirname "$0")/.."

repo=https://github.com/linuxhw/ACPI
commit=d6d30c6ef6f45506567f25a302c64f009d8f5f4e
src=target/acpi-source
pci_repo=https://github.com/linuxhw/LsPCI
pci_commit=716d5be960ffcac591ebb3309361bdce17cf6079
pci_src=target/lspci-source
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
# LsPCI holds some 465,000 reports: fetch the tree without blobs, then only the
# first report (in path order) of each machine the corpus has.
if [ ! -d "${pci_src}/.git" ]; then
    git init -q "${pci_src}"
    git -C "${pci_src}" fetch -q --depth 1 --filter=blob:none "${pci_repo}" "${pci_commit}" \
        || { echo "acpi-replay: cannot fetch ${pci_repo}" >&2; exit 2; }
    git -C "${pci_src}" update-ref HEAD FETCH_HEAD
fi
[ "$(git -C "${pci_src}" rev-parse HEAD)" = "${pci_commit}" ] || { echo "acpi-replay: ${pci_src} is not ${pci_commit}" >&2; exit 2; }
cut -f2 "${out}/manifest.tsv" | tail -n +2 | sort -u > "${out}/hwids.txt"
git -C "${pci_src}" ls-tree -r -z --name-only HEAD | tr '\0' '\n' \
    | awk -F/ 'NR==FNR { h[$1]; next } { for (i = 1; i <= NF; i++) if ($i in h) { if (!($i in seen)) { seen[$i]; print } next } }' \
        "${out}/hwids.txt" - | tr '\n' '\0' \
    | git -C "${pci_src}" checkout -q HEAD --pathspec-from-file=- --pathspec-file-nul || exit 2
(cd tools && python3 -m acpi_corpus --pci "../${pci_src}" "../${out}") || exit 2
(cd userland/acpi_replay_proofs && cargo build --release --quiet --locked) || exit 2
userland/acpi_replay_proofs/target/release/acpi-replay "${out}" target/acpi-replay.tsv
