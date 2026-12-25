# Marketplace: Install a package file

How to install a package file by hand, part of [Marketplace](marketplace.md).

A NONOS program from outside the catalogue comes as one signed file whose name ends in `.nonos`. Its publisher builds it with `tools/nonos-pack`; [Signing and publisher keys](../userland/signing-and-publisher-keys.md#publishers-outside-the-project) says how a publisher program is signed and proved. The `installer` service checks the file with the kernel and writes its four parts into the [file store](../overview/glossary-dma-pool.md#file-store), and on a machine that keeps data into the [package store](../overview/glossary-linux-personality.md#package-store) on the disk too. The standard, hardened, qemu and dev images carry the installer. The air-gapped image does not: its profile drops the installer with the network programs.

### Put the file in /pkgs

`/pkgs` is the folder for package files. A Launchpad tile for each file there, with an `Install package?` panel, is built only with the Cargo feature `desktop-dock`, which no image turns on ([`userland/capsule_desktop_shell/Capsule.mk:33-40`](../../userland/capsule_desktop_shell/Capsule.mk#L33-L40 "desktop-dock")), so every image installs from the Terminal. A fresh boot has no `/pkgs`, and Files cannot read a USB stick, so make the folder in the Terminal and fetch the file into it. `pull` fetches a file over plain HTTP, directly when Direct is the default network and over Tor otherwise ([The network a command uses](terminal-built-in-commands.md#the-network-a-command-uses)). A file already in the file store can be copied there with `cp`.

```sh
mkdir /pkgs
pull example.org/apps/hello.nonos /pkgs/hello.nonos
```

Not tested in this release.

### Install from the Terminal

```sh
pkg install /pkgs/hello.nonos
pkg install /pkgs/hello.nonos --yes
pkg status
pkg remove hello
```

Not tested in this release.

The usage is `pkg install <path> [--yes] | remove <name> | status`.

- `pkg install <path>` checks the file and prints its `name`, `namespace`, `tier` (`enrolled` or `publisher`), `caps` and the first 16 hex digits of its `digest`, then `run again with --yes to install`. It writes nothing. The path may be anywhere in the file store, `/pkgs` or elsewhere.
- `pkg install <path> --yes` checks the file, installs it and prints `installed <name>`.
- `pkg remove <name>` deletes whichever of the installed parts exist, from memory and from the disk store, and prints `removed <name>`.
- `pkg status` says whether the disk store that keeps packages can be used: `store healthy`, `store loaded; a damaged entry was left out`, `no NØNOS disk on this boot: packages are not kept`, or `store error` with a code.

`pkg install` and `pkg remove` run as jobs, so the window keeps drawing while the installer works. `Ctrl+C` stops the waiting, not the install: the installer finishes what it was asked, and its answer is dropped. A second request while one is out is refused with `pkg: the last request is still with the installer; try again shortly`.

### What is checked

The installer reads at most 16 MiB of the file and hands its four parts to the kernel, which runs the checks it runs before any program starts, and starts nothing:

- the manifest names a service and a reply endpoint;
- the [NONOS ID certificate](../overview/glossary-linux-personality.md#nonos-id-certificate) verifies under the [trust anchor](../overview/glossary-stark-proof.md#trust-anchor) built into the kernel;
- the [manifest](../overview/glossary-linux-personality.md#manifest) is bound to that certificate, stays within the namespaces and capabilities it allows, carries signatures that verify, and names this exact program;
- the [attestation trailer](../overview/glossary-amnesic-boot.md#attestation-trailer) verifies, under the root built into the kernel or under a root enrolled on this machine.

The installer then takes the BLAKE3 digest of the whole file. When you approve, or add `--yes`, it reads the file again, checks it again, and installs it only if the digest is the one you were shown, so a file swapped after the prompt is refused. A name that already has any of its four parts in the store, or that a running service answers to, is refused.

Which roots are enrolled decides which packages pass the trailer check. The `Installed software` step of Setup enrolls the root of this machine when you answer `Also software installed here`; see step 13 of [First boot](../install/first-boot.md). A developer root enrolled by hand lasts until reboot.

### Where it lands, and whether it stays

The four parts go to `/capsules/<name>.elf`, `<name>.manifest.bin`, `<name>.nonos_id_cert.bin` and `<name>.zk_trailer.bin`. `/capsules` is read only to every other program.

- On a boot where `Keep data across reboots` is on, each part is also written to the disk store, so the package is still there after a restart. The disk store limits apply, 512 entries and 96 MiB in all; see [Files](files-persistence.md#what-is-kept-after-power-off).
- On an [amnesic boot](../overview/glossary-amnesic-boot.md#amnesic-boot) it is held in memory and works until restart.

### Running it

An installed package opens when its name is typed in a Terminal, and the desktop first asks `Launch third-party app?` ([`userland/capsule_desktop_shell/src/server/handlers/launch_by_name/installed.rs:37-38`](../../userland/capsule_desktop_shell/src/server/handlers/launch_by_name/installed.rs#L37-L38 "pending_consent")), with the note `Its signature is checked as it loads; it gets only its manifest's permissions.` `Approve` has the installer load it, and the kernel runs its checks again before it starts; if it is already running, its window comes forward. The Terminal `install <name>` starts it without the question.

### When a package is refused

`pkg` prints the Terminal line. The Launchpad line is the `Package: ` notice of a package tile, on a `desktop-dock` build only:

| Launchpad | Terminal | When |
|---|---|---|
| `signature or digest failed verification` | `pkg: signature or digest failed verification` | The kernel refused the certificate, a signature or the trailer, or the file changed after you were shown it. |
| `malformed package or path` | `pkg: malformed package or path` | The file is missing, unreadable, over 16 MiB or not a package; its manifest names no endpoints; or the name or path is not valid. |
| `already installed` | `pkg: already installed, remove it first` | The name is taken in the store, or a running service answers to it. |
| `store write failed` | `pkg: store write failed` | The file store, or the disk store behind it, did not take a part. |
| `installer not ready, try again` | `pkg: installer not ready, try again` | The installer is not running or did not answer, as on an air-gapped image, which has none. |
| | `pkg: not installed` | `pkg remove` named nothing that is installed. |
| `installer not ready, try again` | `pkg: malformed reply from installer` | The installer answer could not be read. |
| `the installer refused it` | `pkg failed: -` and a number | Any other answer. |

The desktop list also has `not found`, for an answer that no install gives in this release: a missing file is reported as `malformed package or path`.

## See also

- [Local AI](local-ai.md)
- [Linux programs](linux-programs.md)
- [Privacy networks](privacy-network.md)
- [The desktop](desktop.md#opening-apps)
- [Files](files.md)
- [First boot](../install/first-boot.md)
- [Manifests and capabilities](../userland/manifests-and-capabilities.md)
- [Signing and publisher keys](../userland/signing-and-publisher-keys.md)
