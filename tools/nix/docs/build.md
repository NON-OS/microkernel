# Building NONOS: build and configure

This page covers the build commands and the configuration a build reads.

## Build

Install Nix (https://nixos.org/download) with flakes turned on, then:

```
nix build # the reproducible artifacts for nonos.toml, in./result
nix flake check # every proof crate and every static check
```

That is the whole story on every platform:

| platform | how |
|---|---|
| Linux, any distribution | install Nix, the two commands |
| macOS on Apple silicon | install Nix, the two commands |
| Windows | WSL2 with any Linux distribution, then the same two commands; or open the repository in the devcontainer (`.devcontainer/`, VS Code or Codespaces), which needs neither |

Nothing comes from the host but the source. The toolchain is pinned in
`flake.lock` and `rust-toolchain.toml`, every crate by the sha256 in its own
`Cargo.lock`, every C source by the sha256 in `tools/nix/sources.txt`, and the
build runs in the sandbox of Nix with no network.

STARKs, the prover and verifier the trust path is built on, is pinned once:
the `starks` input in `flake.lock`, which follows STARKs main. The manifests
that use it name the same commit; `tools/nonos-starks-sync` writes the
input commit into every `Cargo.toml` and `Cargo.lock`, and `nix flake check` fails if one
disagrees. `starks-bump.yml` moves the input when main moves and opens a pull
request for a maintainer, since the trust path changes only by the merge of a maintainer. `nix develop` drops you into the
same tools for work by hand; `make` is a short way to type all of this
(`make help`).

The first build compiles everything; the binary cache ([inputs](inputs.md#cache-and-bill-of-materials)) means later ones
fetch what CI already built.

## Configure

`nonos.toml` is the configuration of the one build. `nix build` builds what it
says; `nix build.#<profile>` builds a profile with the rest of the file
unchanged.

| profile | the image | loader policy |
|---|---|---|
| `standard` | the desktop for real hardware: the drivers of `microkernel-full-gui`, first-boot setup, the installer; no serial console for capsules; `make full` adds every app and service a person can use | standard |
| `hardened` | standard, with Secure Boot and a TPM required at boot | production: Secure Boot and a TPM required |
| `airgapped` | hardened, with no network driver, network stack or online program compiled in; installs from offline media only | production |
| `qemu` | the desktop for virtual machines, without the drivers only real hardware has | standard-qemu |
| `dev` | qemu with the development policy of the loader; never sealed for release | dev-qemu |
| `selftest` | dev with the capsule of the attack suite, run at boot and judged by `tools/nonos-selftest`; never sealed for release | dev-qemu |
| `core` | the microkernel and its base capsules, no desktop | standard-qemu |

A profile sets floors. Asking it for less (a weaker loader, a feature it takes
out) fails before anything builds. The features of the kernel are derived from
`Cargo.toml`, so what a profile takes out is not in the binary at all.

Every boot of every image is amnesic: nothing is kept unless the person
chooses to install in first-boot setup. `install = false` takes first-boot
setup and the installer out, so no boot of that image can ever keep anything
or write a disk. `smp`, `rollback_index`, extra `features` and what the
package `store` carries are the other keys.

Every profile but core carries first-boot setup and the installer. The
installer sits in `microkernel-desktop-offline`, the desktop with no network
and no serial console for capsules, and first-boot setup is the
`microkernel-setup-wizard` feature, which brings in neither, so hardened and
airgapped keep both.
`make profiles` prints what each profile is for and what it promises, and
`nix flake check` type-checks the kernel of every profile with exactly its features.
