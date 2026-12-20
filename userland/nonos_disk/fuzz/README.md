# nonos_disk fuzz targets

cargo-fuzz targets for `userland/nonos_disk`, the disk writer of the
installer. Each target drives one parser with arbitrary input and checks
the properties its file states at the top, beyond the absence of a panic.
Every target here is registered in `fuzz/targets.json` under `ci`.

| Target | Input |
|---|---|
| `read_installed` | An installed disk with its table, plan and key sectors and its size damaged |
| `boot_media` | A FAT16 boot stick, with or without a partition table, damaged, asked with the loader or a partition record |
| `kept_answers` | An installed disk with the table and payload of its store and its size damaged |

Run one locally with a nightly toolchain and cargo-fuzz:

    cd userland/nonos_disk/fuzz
    cargo fuzz run read_installed -- -max_total_time=60

A crash leaves its input under `artifacts/<target>/`; the corpus each run
grows is under `corpus/<target>/`.
