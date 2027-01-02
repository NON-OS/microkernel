# apple_stage1_proofs fuzz targets

cargo-fuzz targets for `nonos-apple-stage1`, the first stage on Apple
silicon. Each target drives one parser or device boundary with arbitrary
input and checks the properties its file states at the top, beyond the
absence of a panic. Every target here is registered in `fuzz/targets.json`
under `ci`.

| Target | Input |
|---|---|
| `adt_dart` | An M5-shaped ADT with two DARTs, damaged by the byte edits of the input, or the input itself |
| `adt_power` | An M5-shaped ADT with a power domain table, damaged by the byte edits of the input |
| `adt_usb` | The nodes of both USB-C ports and their DARTs in an M5-shaped ADT, damaged by the byte edits of the input |
| `carry_firmware` | The bytes behind the boot evidence, where the trackpad firmware is looked for |
| `installer_build_manifest` | The lists of macOS the installer finds the trackpad image by |
| `installer_im4p` | The IM4P the installer opens |
| `installer_plist` | A property list the installer reads |
| `installer_trackpad` | The list in the trackpad image, to the file read back by the stage and the kernel |
| `kernel_load` | The ELF of the kernel the stage reads and places, whole or behind a header it takes |

Run one locally with a nightly toolchain and cargo-fuzz:

    cd userland/apple_stage1_proofs/fuzz
    cargo fuzz run adt_dart -- -max_total_time=60

A crash leaves its input under `artifacts/<target>/`; the corpus each run
grows is under `corpus/<target>/`.
