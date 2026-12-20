# Make targets

Look up any `make` target here: what each top-level target runs, the options a QEMU boot takes, and the older `nonos-mk-*` targets in `mk/`.

## How the Makefile works

The top-level [Makefile](../../Makefile) is the short way to type the commands of the flake: each build, check, seal and boot target runs `nix`, and Nix is the one tool you install for them (`Makefile:3-4`). With no target, `make` runs `build` (`.DEFAULT_GOAL`, `Makefile:43`). Try the read-only ones first:

```
make help
make -n build
```

`make help` prints the summary at the top of the Makefile (`help`, `Makefile:84-85`). `make -n TARGET` prints the commands a target would run without running them; `make -n build` prints `nix build .#default`, `nix run .#receipt` and the closing `echo`.

## Build and check

| target | what it does |
|---|---|
| `build`, the default | `nix build .#default`, or `.#<profile>` when `PROFILE` is set, then `nix run .#receipt`, which prints the build receipt and compares it with the receipt committed for that profile (`build`, `Makefile:57-61`) |
| `check` | `nix run .#check-report`: builds every flake check for this host and prints what each proved (`check`, `Makefile:65-66`) |
| `profiles` | prints each [build profile](../overview/glossary-boot-root-record.md#build-profile), what it is for, its privacy posture and its [loader policy](../overview/glossary-linux-personality.md#loader-policy) (`profiles`, `Makefile:75-76`) |
| `shell` | `nix develop`, the pinned toolchain for work by hand (`shell`, `Makefile:78-79`) |
| `doctor` | checks that Nix is installed and can read the flake, with flakes turned on for that check alone, and whether QEMU has hardware virtualization (`doctor`, [`mk/top/boot.mk:44-56`](../../mk/top/boot.mk#L44-L56 "doctor")) |
| `clean` | removes `result`, every `result-*` link and the whole `target` directory (`clean`, `Makefile:81-82`) |
| `help` | prints the summary at the top of the Makefile (`help`, `Makefile:84-85`) |

`make clean` also removes what lives under `target`: sealed images, the development checkout and its throwaway keys, the QEMU data disk, the software [TPM](../overview/glossary-stark-proof.md#tpm) state and the Qwen files fetched into `target/models/files`.

The receipt step writes too. It replaces the committed receipt for that profile in your checkout, except when the build failed to reproduce, and it exits with an error when the same commit and inputs gave other bytes (`main`, `tools/nonos-receipt:243-263`), or when the kernel holds a [capsule](../overview/glossary-boot-root-record.md#capsule) its profile takes out or lacks an installer capsule the profile asks for (`enforcement`, `tools/nonos-receipt:103-126`). [reproducible-builds.md](reproducible-builds.md) explains the verdicts.

## Parts

- [Seal and boot: the targets, their variables, a USB stick, and the options of a QEMU boot](make-targets-boot.md)
- [The `nonos-mk-*` targets in `mk/`](make-targets-mk.md)

## See also

- [The Nix flake](nix-flake.md)
- [Profiles](profiles.md)
- [The seal](seal.md)
- [Host tools](host-tools.md)
- [First boot](../install/first-boot.md)
- [Install to disk](../install/install-to-disk.md)
