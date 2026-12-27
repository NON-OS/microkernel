# `nonos-dev-image`: a development image with no real key

A development image to boot and test, in minutes, with no real key.

```
tools/nonos-dev-image [--profile qemu]
tools/nonos-dev-image --keys-only        the copy and its keys, no image
tools/nonos-dev-image --nsh              with the nsh host capsules
tools/nonos-dev-image --offline          no package mirror, no source recipes
tools/nonos-dev-image --tide             with engine.tide, the Tide engine
tools/nonos-dev-image --profile selftest --stage   the stage lane of ADR 0004, into target/stage
```

With the package mirror on, the guest of the copy fetches it from the relay
of the host at 10.0.2.2:8080, as it fetches the packages of Alpine. The
kernel of the copy pairs the SimpleX window with the listing of its core
under the throwaway market operator of the copy, which signs the catalogue
of the copy.

It builds the development twin of the profile (`<profile>-dev`: the same
kernel features, path-only attestation, the development policy of the
loader) and seals it with throwaway keys, the ones the boot smoke of CI
makes. All of it happens in a copy of this checkout under `target/dev/tree`,
so the throwaway keys are made there and only there, and the release keys
beside a real checkout are never read. The image is
`target/dev/tree/target/release/<profile>-dev/nonos.img`; `make dev-boot`
boots it.

The seal of the copy builds, signs and enrolls the capsules that are not
`dev_only` and only the `dev_only` capsules the image carries: those its
features enable and those its store groups name (`carried` in
`tools/nix/image.nix:107`, read by the seal at
`tools/nonos_seal/__main__.py:70`). The copy keeps the enrollment of the
last image sealed there; sealing a profile with another set enrolls that set
anew, and removes the trust records of the `dev_only` capsules it does not
carry ([ADR 0007](../../adr/0007-dev-set-scoped.md)).

Once the throwaway seal has run it reads back the kernel the seal built,
and stops before handing the image over when the bootloader would refuse
it: a kernel file, or a span of PT_LOAD targets, past the
`MAX_KERNEL_SIZE` of the loader, 512 MiB
(`nonos-bootloader/src/loader/types/constants.rs:128`, `kernel_fit.py`).
Every capsule a feature adds is in the kernel, so an image with many test
capsules can pass it; carry fewer, or split them over two images. The
check waits for the seal because the kernel embeds the trust set of every
capsule it ships, and the copy has none until the seal writes it.

Every output the build reads back is held by a link under `gcroots`: those
of the copy in `target/dev/tree/target/gcroots`, those of the seal beside its
logs until it writes the image. A host that keeps a floor of free disk
collects every store path no root holds, in the middle of a build too.

A development image is never a release: its gates take a capsule on its
Merkle path without the STARK proof, its loader carries the development
override, and the seal refuses to seal it for release.

## Layout

The script keeps the command and its gates, which
`scripts/check_copy_only_features.py` reads in its text. The helpers live
here, one concern per module, and each reads `ROOT` and `TREE` from
`paths` when it runs:

| Module | Concern |
|---|---|
| `paths.py` | the checkout, the copy, build limits, running a command |
| `place.py` | the link from the checkout to the copy outside it |
| `tree.py` | what the copy holds, and its commits |
| `trust.py` | the throwaway keys, and the SimpleX core key the kernel pins |
| `features.py` | features added to the copy alone, each behind its gate |
| `devkit.py` | the nsh host capsules and the records of the devkit |
| `network.py` | the package mirror: the relay of the host, or offline |
| `sources.py` | the content of the source recipes |
| `drive.py` | the packages drive of `--rust-drive` |
| `toolchain_records.py` | the records file of the copy, written from the trees of `--toolchain` |
| `medium.py` | the app images of the toolchain listings on the stick of `make full`, at `/toolchains/linux` |
| `cli.py` | the command line |
