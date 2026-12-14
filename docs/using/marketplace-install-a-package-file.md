# Marketplace: Install a package file

The second part of [Marketplace](marketplace.md).

A NONOS program from outside the catalogue comes as one signed file whose name ends in `.nonos`. Its publisher builds it with `tools/nonos-pack`; [Signing and publisher keys](../userland/signing-and-publisher-keys.md#publishers-outside-the-project) says how a publisher program is signed and proved. The `installer` service checks the file with the kernel and writes its four parts into the [file store](../overview/glossary-dma-pool.md#file-store), and on a machine that keeps data into the [package store](../overview/glossary-linux-personality.md#package-store) on the disk too. The standard, hardened, qemu and dev images carry the installer. The air-gapped image does not: its profile drops the installer with the network programs.

### Put the file in /pkgs

The Launchpad offers each `.nonos` file in the folder `/pkgs` as a tile, named after the file without `.nonos`. The desktop looks in `/pkgs` again each time the file store changes. A fresh boot has no `/pkgs`, and Files cannot read a USB stick, so make the folder in the Terminal and fetch the file into it. `pull` fetches a file over plain HTTP, directly when Direct is the default network and over Tor otherwise ([The network a command uses](terminal-built-in-commands.md#the-network-a-command-uses)). A file already in the file store can be copied there with `cp`.

```sh
mkdir /pkgs
pull example.org/apps/hello.nonos /pkgs/hello.nonos
```

Not tested in this release.

### Install from the Launchpad

Open the Launchpad and click the package tile. The desktop asks the installer to check the file, and shows `Install package?` with what the kernel verified:

- the name it installs under, which is the last part of its namespace, never the file name;
- the namespace, for example `com.example.gui_demo`;
- its tier, `NONOS-enrolled` for a namespace under `systems.nonos`, otherwise `Publisher-signed`;
- every [capability](../overview/glossary-boot-root-record.md#capability) it would hold. When the list does not fit, the last line reads `! caps hidden - do not approve`.

`Approve` installs it, and the notices say `installing <name>`, then `installed <name>`. `Cancel`, `Esc` or a click outside the panel installs nothing. The file stays in `/pkgs` afterwards; delete it when you no longer need it.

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
- `pkg status` says whether the disk store that keeps packages can be used: `store healthy`, `store loaded; a damaged entry was left out`, `no NONOS disk on this boot: packages are not kept`, or `store error` with a code.

`pkg install` and `pkg remove` run as jobs, so the window keeps drawing while the installer works. `Ctrl+C` stops the waiting, not the install: the installer finishes what it was asked, and its answer is dropped. A second request while one is out is refused with `pkg: the last request is still with the installer; try again shortly`.

### What is checked

The installer reads at most 16 MiB of the file and hands its four parts to the kernel, which runs the checks it runs before any program starts, and starts nothing:

- the manifest names a service and a reply endpoint;
- the [NONOS ID certificate](../overview/glossary-linux-personality.md#nonos-id-certificate) verifies under the [trust anchor](../overview/glossary-stark-proof.md#trust-anchor) built into the kernel;
- the [manifest](../overview/glossary-linux-personality.md#manifest) is bound to that certificate, stays within the namespaces and capabilities it allows, carries signatures that verify, and names this exact program;
- the [attestation trailer](../overview/glossary-amnesic-boot.md#attestation-trailer) verifies, under the root built into the kernel or under a root enrolled on this machine.

The installer then takes the BLAKE3 digest of the whole file. When you approve, or add `--yes`, it reads the file again, checks it again, and installs it only if the digest is the one you were shown, so a file swapped after the prompt is refused. A name that already has any of its four parts in the store, or that a running service answers to, is refused.

Which roots are enrolled decides which packages pass the trailer check. The `Installed software` step of Setup enrolls the root of this machine when you answer `Also software installed here`; see step 11 of [First boot](../install/first-boot.md). A developer root enrolled by hand lasts until reboot.

### Where it lands, and whether it stays

The four parts go to `/capsules/<name>.elf`, `<name>.manifest.bin`, `<name>.nonos_id_cert.bin` and `<name>.zk_trailer.bin`. `/capsules` is read only to every other program.

- On a boot where `Keep data across reboots` is on, each part is also written to the disk store, so the package is still there after a restart. The disk store limits apply, 512 entries and 96 MiB in all; see [Files](files.md#what-is-kept-after-power-off).
- On an [amnesic boot](../overview/glossary-amnesic-boot.md#amnesic-boot) it is held in memory and works until restart.

### Running it

An installed package gets its own Launchpad tile under its name. Each click on that tile asks `Launch third-party app?`, with the note `Its signature is checked as it loads; it gets only its manifest permissions.` `Approve` has the installer load it, and the kernel runs its checks again before it starts; if it is already running, its window comes forward. The Terminal `install <name>` starts it without the question.

### When a package is refused

The Launchpad shows `Package: ` and the reason, and `pkg` prints its own line:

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

## Where this comes from

The code behind each section, at the commit in the footer.

- What you can install
  - The 20 tiers: `userland/capsule_market/linux-guests.json`, and the empty Linux list: `userland/capsule_market/linux-packages.txt`.
  - The tabs: `TABS` in [`userland/capsule_app_store/src/store/tab.rs:33`](../../userland/capsule_app_store/src/store/tab.rs#L33 "TABS"), and the empty-tab lines: `empty` in [`userland/capsule_app_store/src/store/tab.rs:52-61`](../../userland/capsule_app_store/src/store/tab.rs#L52-L61 "empty").
  - Only listings under `linux.` install: `ask` in [`userland/capsule_app_store/src/store/install.rs:28-44`](../../userland/capsule_app_store/src/store/install.rs#L28-L44 "ask").
  - The signed catalogue in the build: `signedInputs` in `tools/nix/capsules.nix`, and a seal that leaves it as it is: `seal` in `tools/nonos_seal/market.py`.
  - The payment capsule no profile embeds: `userland/capsule_payment`.
- Use the Marketplace window
  - The keys: `on_key` in [`userland/capsule_app_store/src/store/event_keys.rs:32-57`](../../userland/capsule_app_store/src/store/event_keys.rs#L32-L57 "on_key") and `act` in [`userland/capsule_app_store/src/store/event_actions.rs:29-66`](../../userland/capsule_app_store/src/store/event_actions.rs#L29-L66 "act").
- Use the Terminal
  - The four `market` forms: `USAGE` in [`userland/capsule_terminal/src/command/builtin/market/run.rs:21-22`](../../userland/capsule_terminal/src/command/builtin/market/run.rs#L21-L22 "USAGE").
- How a listing is checked before it installs
  - The built-in and newer catalogue: `PATH` and `BASELINE` in [`userland/capsule_market/src/boot_index.rs:22-31`](../../userland/capsule_market/src/boot_index.rs#L22-L31 "BASELINE").
  - One trusted operator key: `TRUSTED_OPERATORS` in [`userland/capsule_market/src/bootstrap_trust/keys.rs:23`](../../userland/capsule_market/src/bootstrap_trust/keys.rs#L23 "TRUSTED_OPERATORS").
  - The six gates: `GATES` in [`userland/market_proto/src/readiness.rs:24-31`](../../userland/market_proto/src/readiness.rs#L24-L31 "GATES"), decided by `evaluate` in [`userland/capsule_market/src/install_ready/checks.rs:28-63`](../../userland/capsule_market/src/install_ready/checks.rs#L28-L63 "evaluate").
  - The kernel second ask and the hand-off to `app.linux.install`: `install` in [`src/userspace/init/linux_jobs/service.rs:47-73`](../../src/userspace/init/linux_jobs/service.rs#L47-L73 "install").
  - The chat program held to its BLAKE3: `install` in [`userland/capsule_linux/src/linux/install/tier/install.rs:40-54`](../../userland/capsule_linux/src/linux/install/tier/install.rs#L40-L54 "install"), with `pinned` in [`userland/capsule_linux/src/linux/install/tier/program.rs:29`](../../userland/capsule_linux/src/linux/install/tier/program.rs#L29 "pinned").
  - A Linux package and what it depends on: `closure` and `fetch` in `install_all` at [`userland/capsule_linux/src/linux/install/run.rs:45-69`](../../userland/capsule_linux/src/linux/install/run.rs#L45-L69 "install_all").
  - The two `Installed software` answers: `MODES` in [`userland/capsule_setup_wizard/src/render/screens/local_software.rs:24`](../../userland/capsule_setup_wizard/src/render/screens/local_software.rs#L24 "MODES").
- What needs a network
  - Linux packages over Tor: `for_installs` in [`userland/nonos_route_link/src/chosen.rs:46-48`](../../userland/nonos_route_link/src/chosen.rs#L46-L48 "for_installs").
- Where installs are kept
  - The held-in-memory line: `installed_line` in [`userland/market_proto/src/reason/line.rs:25-32`](../../userland/market_proto/src/reason/line.rs#L25-L32 "installed_line").
- When an install stops
  - The reasons, and when Retry is offered: `reason` in [`userland/market_proto/src/reason/line.rs:54-59`](../../userland/market_proto/src/reason/line.rs#L54-L59 "reason").
  - Host tests that pass: `market_proofs` (62 tests).
- Install a package file
  - What the installer does: `userland/capsule_installer/README.md`.
  - The images that carry it: `nonos-capsule-installer` in the `microkernel-desktop-base` list in `Cargo.toml`, dropped from the air-gapped profile by `networkFeatures` in [`tools/nix/config.nix:50-58`](../../tools/nix/config.nix#L50-L58 "networkFeatures").
- Put the file in /pkgs
  - The tiles: `refresh` in [`userland/capsule_desktop_shell/src/server/packages.rs:28-45`](../../userland/capsule_desktop_shell/src/server/packages.rs#L28-L45 "refresh").
- Install from the Launchpad
  - The `Install package?` panel: `begin` in [`userland/capsule_desktop_shell/src/server/handlers/pkg_install.rs:21-31`](../../userland/capsule_desktop_shell/src/server/handlers/pkg_install.rs#L21-L31 "begin").
  - The hidden-caps line: `TRUNCATED` in [`userland/capsule_desktop_shell/src/render/pkg_consent.rs:20`](../../userland/capsule_desktop_shell/src/render/pkg_consent.rs#L20 "TRUNCATED").
- Install from the Terminal
  - The `pkg` usage: `USAGE` in [`userland/capsule_terminal/src/command/builtin/nox/pkg/work.rs:35`](../../userland/capsule_terminal/src/command/builtin/nox/pkg/work.rs#L35 "USAGE").
  - The store lines of `pkg status`: `status` in [`userland/capsule_terminal/src/command/builtin/nox/pkg/manage.rs:28`](../../userland/capsule_terminal/src/command/builtin/nox/pkg/manage.rs#L28 "status").
  - Ctrl+C stops only the waiting: `stop_waiting` in [`userland/capsule_terminal/src/command/builtin/nox/pkg/job_step.rs:48`](../../userland/capsule_terminal/src/command/builtin/nox/pkg/job_step.rs#L48 "stop_waiting").
- What is checked
  - The 16 MiB limit: `MAX_PACKAGE` in [`userland/capsule_installer/src/server/handlers/pkg_query.rs:26`](../../userland/capsule_installer/src/server/handlers/pkg_query.rs#L26 "MAX_PACKAGE").
  - The kernel checks: `run` in [`src/syscall/microkernel/capsule_verify/verify.rs:48-83`](../../src/syscall/microkernel/capsule_verify/verify.rs#L48-L83 "run"), with the trailer under `verify_capsule_attestation` in [`src/security/capsule_attest/verify.rs:33`](../../src/security/capsule_attest/verify.rs#L33 "verify_capsule_attestation").
  - The digest checked again on approval: `pkg_commit` in [`userland/capsule_installer/src/server/handlers/pkg_commit.rs:39-51`](../../userland/capsule_installer/src/server/handlers/pkg_commit.rs#L39-L51 "pkg_commit").
- Where it lands, and whether it stays
  - The four parts' names: `EXTS` in [`userland/capsule_installer/src/server/handlers/pkg_paths.rs:23`](../../userland/capsule_installer/src/server/handlers/pkg_paths.rs#L23 "EXTS").
  - Written to the disk store when data is kept: `may_persist` in [`userland/capsule_vfs/src/server/handlers/store_install.rs:62`](../../userland/capsule_vfs/src/server/handlers/store_install.rs#L62 "may_persist").
- Running it
  - The launch question: `Target::Installed` in [`userland/capsule_desktop_shell/src/server/handlers/launchpad_launch.rs:39-44`](../../userland/capsule_desktop_shell/src/server/handlers/launchpad_launch.rs#L39-L44 "Installed").
- When a package is refused
  - The refusal lines: `package` in [`userland/capsule_desktop_shell/src/state/says/refusals.rs:23-34`](../../userland/capsule_desktop_shell/src/state/says/refusals.rs#L23-L34 "package") and `error` in [`userland/capsule_terminal/src/command/builtin/nox/pkg/emit.rs:38-46`](../../userland/capsule_terminal/src/command/builtin/nox/pkg/emit.rs#L38-L46 "error").

## See also

- [Local AI](local-ai.md)
- [Linux programs](linux-programs.md)
- [Privacy networks](privacy-network.md)
- [The desktop](desktop.md#the-launchpad)
- [Files](files.md)
- [First boot](../install/first-boot.md)
- [Manifests and capabilities](../userland/manifests-and-capabilities.md)
- [Signing and publisher keys](../userland/signing-and-publisher-keys.md)
