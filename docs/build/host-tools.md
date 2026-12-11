# Host tools

Look up what each program under `tools/` does, what runs it and how to call it yourself: all of them run on the build machine, never on NONOS.

## How to run them

Run every tool from the root of the checkout. The Python tools run as `python3 tools/<name>`, the shell tools as `tools/<name>`. Tools that need the pinned toolchain run inside the flake shell, which `make shell` opens with `nix develop` (`shell`, `Makefile:104-105`).

The tables below say what runs each tool:

- a make target, such as `make check`. The `nonos-mk-*` targets live in `mk/` and enter `nix develop` on their own when you are outside it (`NONOS_IN_FLAKE`, `Makefile:144-150`);
- a flake app (`nix run .#<app>`) or a flake check (`nix flake check`, or `make check`);
- a GitHub workflow under `.github/workflows`;
- the [seal](../overview/glossary-rollback-index.md#seal), which calls several of them in turn;
- you, by hand, when nothing in the tree calls it.

`tools/` holds 65 entries. Some are a launcher and the package it starts, such as `tools/nonos-qemu` and `tools/nonos_qemu`; those share a row. `tools/nix` holds the files of the flake itself, described in [The Nix flake](nix-flake.md).

Where the text says an example was run, it was run on this tree at this commit. Every other example was not tested in this release.

## How the store and boot tools fit together

```mermaid
flowchart LR
    fetch[nonos-linux-fetch] --> sysroot[sysroot]
    sysroot --> lpack[nonos-linux-pack]
    ubuild[nonos-linux-userland-build] --> spack[nonos-store-pack]
    lpack --> spack
    spack --> image[disk image]
    image --> scheck[nonos-store-check]
    image --> qemu[nonos_qemu]
    qemu --> drive[nonos-drive]
    relay[nonos-mirror-relay] --> qemu
```

A Linux program reaches a disk image in one of two ways. The build compiles the programs of the image itself with `nonos-linux-userland-build`, and each one is signed and [enrolled](../overview/glossary-dma-pool.md#enrollment) like a [capsule](../overview/glossary-boot-root-record.md#capsule), with the three files that prove it beside it in the store (`linux_userland_files`, [`userland/linux_userland/Userland.mk:128-155`](../../userland/linux_userland/Userland.mk#L128-L155 "linux_userland_files")). For any other program, `nonos-linux-fetch` unpacks Alpine packages into a sysroot and `nonos-linux-pack` works out which files the program needs; nothing on that path signs it. Both end in `nonos-store-pack`, which writes the [package store](../overview/glossary-linux-personality.md#package-store) into the disk image. `nonos-store-check` reads that store back the way the system will. `tools/nonos_qemu` boots the image, `nonos-drive` operates it, and `nonos-mirror-relay` serves package mirrors to it.

## Boot and drive

| tool | what it does | run by | example |
|---|---|---|---|
| `tools/nonos_qemu`, started by `tools/nonos-qemu` | boots a sealed image under QEMU on a q35 machine with UEFI firmware; `devices` adds a virtio display and RNG, a USB controller, Intel HD Audio, a network card unless `--net off`, a [TPM](../overview/glossary-stark-proof.md#tpm) on a CRB interface with `--tpm`, and a QMP control socket ([`tools/nonos_qemu/machine.py:130-142`](../../tools/nonos_qemu/machine.py#L130-L142 "ingress_path")); each boot lays the system partition and the variable store fresh, and `--keep-machine` boots on that of the last boot instead (`disk.vars_store`, `tools/nonos_qemu/disk.py`) | `make boot`, `make dev-boot` and `nix run .#qemu` (`qemu`, [`tools/nix/apps.nix:43-53`](../../tools/nix/apps.nix#L43-L53 "qemu")) | `nix run .#qemu -- --tpm --headless --timeout 600` |
| `tools/nonos-dev-image` | builds the [development image](../overview/glossary-claim-epoch.md#development-image) of a [build profile](../overview/glossary-boot-root-record.md#build-profile), that of the `qemu` profile unless `--profile` names another, in a copy of the checkout under `target/dev/tree`, and seals it with throwaway keys made in that copy (`TREE`, `tools/nonos-dev-image:18-45`) | `make dev-image` (`DEV_ATTR`, `Makefile:73-75`) | `make dev-image PROFILE=hardened` |
| `tools/nonos-drive` | boots an image headless with a software TPM, then works it like a person from a list of steps over the QEMU control socket, taking screenshots (`QMP`, `tools/nonos-drive`, `tools/nonos_drive/`); an `until` step that times out first writes the registers of every CPU and the code at the PC of each one to `DIR/stuck.txt` (`tools/nonos_drive/dump.py`) | by hand | `python3 tools/nonos-drive --image IMG --out target/drive shot:start` |
| `tools/nonos-mirror-relay` | serves five package mirrors to a booted guest over plain HTTP on loopback, fetching each path over HTTPS and caching it, and a package the market catalogue lists only as the bytes its lock pins (`HOSTS`, `tools/nonos-mirror-relay:52`; `tools/nonos_mirror_relay/pins.py`) | by hand | `nix develop --command python3 tools/nonos-mirror-relay --cache target/mirror-cache` |

[Make targets](make-targets.md) lists every option of a QEMU boot.

### Drive a booted image

`nonos-drive` starts `nix run .#qemu` with your image, `--tpm`, `--headless` and the [serial console](../overview/glossary-rollback-index.md#serial-console) written to `serial.log` in the output folder. It waits up to 600 seconds for the QEMU control socket, runs the steps in order, and stops the machine at the end (`main`, `tools/nonos-drive:95-128`). Each step is a word and an argument (`run`, `tools/nonos-drive:67-92`):

| step | what it does |
|---|---|
| `until:TEXT` or `until:TEXT:SECS` | waits for `TEXT` on the serial console, 600 seconds unless `SECS` says otherwise |
| `wait:SECS` | sleeps |
| `shot:NAME` | saves a screenshot as `NAME.png` in the output folder |
| `key:A+B` | presses keys together, by QEMU key name: `ret`, `tab`, `esc`, `ctrl`, `alt`, `shift`, `f1`, a letter |
| `type:TEXT` | types the text |
| `move:DX,DY` | moves the mouse by `DX`, `DY` |
| `click` or `click:right` | presses and releases a mouse button |

`--steps FILE` reads more steps from a file, one per line, and skips blank lines and lines that start with `#` (`steps`, `tools/nonos-drive:104-106`). A wait that does not see its text stops the run, and the tool exits 1. Init writes `Capsules spawned` once it has started the [capsules](../overview/glossary-boot-root-record.md#capsule), and only when none failed to spawn; otherwise it writes `[INIT] capsule spawn incomplete: N failed` and the wait never ends (`report`, `src/userspace/init/spawn_report.rs`). So this boots the development image, waits for that line and takes a screenshot:

```
python3 tools/nonos-drive --image target/dev/tree/target/release/qemu-dev/nonos.img \
  --out target/drive 'until:Capsules spawned:900' wait:20 shot:desktop
```

Not tested in this release.

### Serve package mirrors to a guest

`nonos-mirror-relay` listens on `127.0.0.1`, port 8080 unless `--port` names another (`main`, `tools/nonos-mirror-relay:109-137`). It answers a GET only when the Host line names `dl-cdn.alpinelinux.org`, `geo.mirror.pkgbuild.com`, `www.blackarch.org`, `deb.debian.org` or `kali.download`; any other Host line, and any path that holds `..` or does not start with `/`, gets 403 (`do_GET`, `tools/nonos-mirror-relay:67-73`). It fetches the path over HTTPS through the proxy `HTTPS_PROXY` names, or directly when none is set, and keeps each file it fetched in the `--cache` folder under the SHA-256 of host and path (`fetcher` and `do_GET`, `tools/nonos-mirror-relay:55-83`). The relay checks no signature: the guest does. It does hold one thing to a pin. A package `userland/capsule_market/linux-catalogue.lock.json` lists, at its locked version from Alpine v3.20 x86_64, is served only when its BLAKE3 is the `B` of the lock; otherwise the relay answers 502 and drops the cached copy (`checked`, `tools/nonos_mirror_relay/pins.py`; tests in `test_pins.py`, run with the static checks). It holds a package to its pin with `b3sum`, so it runs inside the shell of the flake and refuses to start when `b3sum` is not on the PATH (`main`, `tools/nonos-mirror-relay`). `--tamper APP`, repeatable, serves the package of that locked app with its last byte changed, and logs it `TAMPERED`, so a boot can show the guest refusing bytes its pin does not name. `--content DIR` makes it the NONOS package mirror of a development image as well: a GET for `/linux/<64 hex>.tar` with `10.0.2.2` as the Host line is answered from DIR, never fetched, and only when the BLAKE3 of the file is its name; otherwise 502, or 404 when DIR has no such file (`answer`, `tools/nonos_mirror_relay/content.py`; tests in `test_content.py`).

This was run on this tree, with `$CACHE` set to an empty folder:

```
python3 tools/nonos-mirror-relay --port 18080 --cache "$CACHE" &
curl -s -o /dev/null -w '%{http_code}\n' --noproxy '*' -H 'Host: example.com' http://127.0.0.1:18080/index.html
```

It printed `403`, and the relay logged `refused example.com/index.html`.

A QEMU guest on user networking reaches the host loopback at `10.0.2.2` (`tools/nonos-mirror-relay:17-34`). A guest uses the relay for Alpine only when its [Linux personality](../overview/glossary-linux-personality.md#linux-personality) is a development build, compiled with the `dev-mirror` feature of capsule_linux, which the capsule set of every `<profile>-dev` image has: its Alpine mirror is then `10.0.2.2` port 8080, asked with `dl-cdn.alpinelinux.org` as the Host line, and the Alpine signatures still authenticate the bytes (`AT` and `mirror`, [`userland/capsule_linux/src/linux/install/mirror.rs:38-51`](../../userland/capsule_linux/src/linux/install/mirror.rs#L38-L51 "mirror")). No release build has that path, and every build refuses `NONOS_ALPINE_MIRROR` ([The development mirror](dev-mirror.md)). Every other download goes over [Tor](../overview/glossary-stark-proof.md#tor-network). The Debian and pacman installers have no default mirror: they fetch nothing unless the build sets `NONOS_DEB_MIRROR` with `NONOS_DEB_HOST`, `NONOS_DEB_ROOT` and `NONOS_DEB_SUITE` (`source`, [`userland/capsule_linux/src/linux/install/deb/source.rs:39-45`](../../userland/capsule_linux/src/linux/install/deb/source.rs#L39-L45 "source")), or `NONOS_PACMAN_MIRROR` with `NONOS_PACMAN_HOST` and `NONOS_PACMAN_PATH` (`source`, [`userland/capsule_linux/src/linux/install/pacman/source.rs:36-42`](../../userland/capsule_linux/src/linux/install/pacman/source.rs#L36-L42 "source")). The flake sets the Debian ones from `linux_debian` in `nonos.toml`: the Kali archive, `kali.download:80` under `/kali`, suite `kali-rolling`, reached over the route the person chose (`tools/nix/capsules.nix`), and in a development build at the relay, asked as `kali.download` ([The development mirror](dev-mirror.md)). Nothing sets the pacman ones.

## Store and packages

| tool | what it does | run by | example |
|---|---|---|---|
| `tools/nonos-store-pack` | writes the store into an existing image in place: a `NONOSTR1` header, 128-byte table entries and 512-byte aligned payloads, each with a 128-bit FNV-1a digest (`MAGIC`, `tools/nonos-store-pack:5-14`); it refuses a store over 512 entries, 96 MiB loaded or 20 MiB streamed, which the system would refuse whole (`MAX_ENTRIES`, `tools/nonos-store-pack:58-86`) | the seal (`STORE_LBA`, [`tools/nonos_seal/media.py:29-38`](../../tools/nonos_seal/media.py#L29-L38 "STORE_LBA")) and the make build, for the QEMU disk (`NONOS_STORE_ENTRIES`, [`mk/40-run.mk:184-189`](../../mk/40-run.mk#L184-L189 "NONOS_STORE_ENTRIES")) and the stick (`USB_IMG`, `mk/20-build.mk:1351-1360`) | `python3 tools/nonos-store-pack --image disk.img --lba 256 --entry /Documents/a.txt=a.txt` |
| `tools/nonos-store-check` | reads the store of an image or a stick by the rules of the [file store](../overview/glossary-dma-pool.md#file-store) itself, entry by entry, says what it would stage and what it would refuse, and exits 0 only for a store it stages whole (`STORE_BASE_LBA`, `tools/nonos-store-check:17-42`) | by hand | `python3 tools/nonos-store-check target/release/standard/nonos.img` |
| `tools/nonos-pack` | a Rust program that packs a capsule [manifest](../overview/glossary-linux-personality.md#manifest), ELF, [NONOS ID certificate](../overview/glossary-linux-personality.md#nonos-id-certificate) and [attestation trailer](../overview/glossary-amnesic-boot.md#attestation-trailer) into one `.nonos` file with the magic `NOS1`, signed with Ed25519 and ML-DSA-65 [publisher](../overview/glossary-peer-list.md#publisher) seeds (`MAGIC`, [`tools/nonos-pack/src/container/types.rs:68`](../../tools/nonos-pack/src/container/types.rs#L68 "MAGIC")); `unpack` writes the four parts to a folder without checking them, and `verify` checks both signatures against the publisher keys in the certificate of the package itself, not that certificate against the trust anchor (`verify`, [`tools/nonos-pack/src/sign/verify.rs:27-48`](../../tools/nonos-pack/src/sign/verify.rs#L27-L48 "verify")) | built by the make build (`NONOS_PACK_BIN`, `mk/20-build.mk:376-379`) and by the flake as `host-nonos-pack`; `tools/nonos-app pack` calls it | `nonos-pack verify --in app.nonos` |
| `tools/nonos-linux-pack` | reads the ELF of a program for its interpreter and its `DT_NEEDED` libraries, resolves each inside a sysroot, and prints the entries for `nonos-store-pack`, or hands them to it with `--image`; a library it cannot find fails the run ([`tools/nonos_linux_pack/__init__.py:24-32`](../../tools/nonos_linux_pack/__init__.py#L24-L32 "DT_NEEDED")). `syscalls --from-log LOG...` prints the set the runs of the project measured, from the nonos.prove `[PROVE] syscall buckets ok=` lines, as the `calls=` of policies.txt, with exit and exit_group in and bucket 512 out (`tools/nonos_linux_pack/syscalls.py`). `policy` writes a market release 256-byte guest_policy from the program, its services, that set, an optional destination list, and the publisher key, app and release names, which give listing_id and release_id by the rule of marketplace_abi; it refuses a set that is not market ready and signs nothing (`tools/nonos_linux_pack/policy_cli.py`) | by hand, and by `nonos-linux-fetch` to learn what is missing (`missing`, `tools/nonos-linux-fetch:112-125`) | `python3 tools/nonos-linux-pack --sysroot target/alpine --program usr/bin/jq` |
| `tools/nonos-linux-fetch` | reads the Alpine package index, installs into the sysroot each package that provides a missing library, and repeats until the closure is whole (`MIRROR`, `tools/nonos-linux-fetch:17-41`) | by hand | `python3 tools/nonos-linux-fetch --sysroot target/alpine --package jq --program usr/bin/jq` |

### Check a store the way the system reads it

`nonos-store-check` applies the rules the file store applies at boot: the header magic and version, at most 512 entries, every extent between the end of the table and sector 245,760, a name the file store accepts, the two budgets in table order, and the digest of every loaded entry that carries one (`STORE_END_LBA`, `tools/nonos-store-check:17-49`). Any refusal is what the file store reports as store status 9. Two tests hold the limits of both store tools to those of the disk map (`the_store_packer_writes_the_container_the_map_describes`, [`userland/nonos_disk_map/tests/host_tools_agree.rs:29-41`](../../userland/nonos_disk_map/tests/host_tools_agree.rs#L29-L41 "the_store_packer_writes_the_container_the_map_describes"), and `the_store_checker_reads_by_the_maps_limits`, [`userland/nonos_disk_map/tests/host_tools_agree.rs:49-58`](../../userland/nonos_disk_map/tests/host_tools_agree.rs#L49-L58 "the_store_checker_reads_by_the_maps_limits")). No flake check, workflow or make target runs them, and they were not run on this tree.

This was run on this tree. It packs one file into a scratch image, checks it, flips one payload byte with `nonos-flip-byte`, and checks again:

```
d=$(mktemp -d)
truncate -s 1M "$d/store.img"
printf 'hello\n' > "$d/hello.txt"
python3 tools/nonos-store-pack --image "$d/store.img" --lba 256 --entry /Documents/hello.txt="$d/hello.txt"
python3 tools/nonos-store-check "$d/store.img"
python3 tools/nonos-flip-byte "$d/store.img" "$d/bad.img" --at 197120
python3 tools/nonos-store-check "$d/bad.img"
```

The first check marks the entry `ok`, ends with `loaded 6 of 100663296 bytes, streamed 0 of 20971520; 0 refused` and exits 0. The second marks the same entry `REFUSED` with `(its digest does not match its bytes)`, ends with `vfs would report store status 9` and exits 1.

### Pack a Linux program from Alpine

`nonos-linux-fetch` reads the `main` and `community` indexes of an Alpine release (`BRANCHES`, `tools/nonos-linux-fetch:40-41`), `v3.20` for `x86_64` unless `--release` and `--arch` say otherwise. It gives up after 16 rounds unless `--rounds` says otherwise, and sooner when no package provides a missing library (`main`, `tools/nonos-linux-fetch:164-220`). It takes the index as fetched over TLS and does not check the signature of the index itself (`index`, `tools/nonos-linux-fetch:53-60`). Each package must chain to its index entry or the run stops: the SHA-1 of the control section must match the index checksum, and the SHA-256 of the data section must match the hash the control section names (`verify`, `tools/nonos-linux-fetch:94-109`). `install` then unpacks the package into the sysroot, leaving out the members whose names start with a dot, and runs nothing it unpacks (`install`, `tools/nonos-linux-fetch:148-160`). `safe` strips the leading dots and slashes from the name of each member, drops a member whose name still holds `..`, and points an absolute link target back inside the sysroot (`safe`, `tools/nonos-linux-fetch:128-146`). Downloads go to `.apk-cache` in the current folder unless `--cache` names another. When the closure is whole, `nonos-linux-pack` turns it into store entries:

```
python3 tools/nonos-linux-fetch --sysroot target/alpine --package jq --program usr/bin/jq
python3 tools/nonos-linux-pack --sysroot target/alpine --program usr/bin/jq
```

Not tested in this release.

Neither tool signs anything. A vendor program is signed through the capsule template, a trailer comes only from the enrollment of the project, and a market program is trusted through its release signed guest_policy, which the installer vouches for. The Linux personality runs a program from the store only when its proof verifies (`prove`, [`userland/capsule_linux/src/linux/start_guest.rs:26-29`](../../userland/capsule_linux/src/linux/start_guest.rs#L26-L29 "prove")), and maps a file executable only when it is proved (`proven`, [`userland/capsule_linux/src/linux/call/mem/map_file.rs:35-38`](../../userland/capsule_linux/src/linux/call/mem/map_file.rs#L35-L38 "proven")). A program packed only this way carries no proof, so the personality refuses it when it starts.

### Build the Linux programs of the image

| tool | what it does | run by | example |
|---|---|---|---|
| `tools/nonos-linux-userland-build`, with one recipe per program in `tools/linux-userland` | builds one program from its upstream source, held to the sha256 `tools/nix/sources.txt` pins (`fetch`, `tools/nonos-linux-userland-build:48-65`), as a static x86-64 Linux binary, stripped: C programs against musl with the pinned zig, non-PIE (`CFLAGS`, `tools/nonos-linux-userland-build:67-72`), Rust programs such as `rg` with cargo, linked by that zig (`crate_build`, [`tools/linux-userland/lib/crate.sh:12-49`](../../tools/linux-userland/lib/crate.sh#L12-L49 "crate_build")), and `gojq` with Go, cgo off (`CGO_ENABLED`, [`tools/linux-userland/gojq.sh:62`](../../tools/linux-userland/gojq.sh#L62 "CGO_ENABLED")); `NONOS_SRC_CACHE` keeps the downloads (`tools/nonos-linux-userland-build:25-35`) | the flake, one package per program (`programs`, `tools/nix/default.nix:99`), and the make build (`LINUX_USERLAND_TOOLS`, [`userland/linux_userland/Userland.mk:11-19`](../../userland/linux_userland/Userland.mk#L11-L19 "LINUX_USERLAND_TOOLS")) | `nix build .#linux-sqlite3` |
| `tools/nonos-busybox-build` | builds the Linux personality BusyBox 1.36.1 from its pinned sha256 with the committed config, static against musl (`VERSION`, `tools/nonos-busybox-build:37-51`) | the flake package `busybox`, and the `busybox-source` check, which compares it with the committed `busybox.elf` (`busybox`, [`tools/nix/checks.nix:501-502`](../../tools/nix/checks.nix#L501-L502 "busybox")); that check failed at this commit | `nix build .#busybox` |
| `tools/nonos-zig` | prints the path of the pinned zig 0.16.0 from `NONOS_ZIG`, and refuses outside the flake (`tools/nonos-zig:15-27`) | `nonos-linux-userland-build` (`zig`, `tools/nonos-linux-userland-build:34`) | `nix develop --command tools/nonos-zig` |
| `tools/nonos-cmake` | prints the path of the pinned cmake 4.4.3 from `NONOS_CMAKE`, which configures llama.cpp, and refuses outside the flake (`tools/nonos-cmake:15-26`) | the `qwenchat` recipe (`cmake`, [`tools/linux-userland/qwenchat.sh:20`](../../tools/linux-userland/qwenchat.sh#L20 "cmake")) | `nix develop --command tools/nonos-cmake` |
| `tools/nonos-python-stdlib-zip` | writes the CPython standard library as `python312.zip`, sources with unchecked hash-based bytecode, without the tests, Tk, IDLE and pip, with fixed dates and paths (`main`, `tools/nonos-python-stdlib-zip:14-67`) | the `python` recipe (`nonos-python-stdlib-zip`, [`tools/linux-userland/python.sh:168`](../../tools/linux-userland/python.sh#L168 "python")) | `python3 tools/nonos-python-stdlib-zip SRC BUILD_ROOT REPO_ROOT OUT` |

Run outside the flake on this tree, `tools/nonos-zig` printed `nonos-zig: the pinned zig comes from the flake; run this inside nix develop` and exited 1. [Linux programs](../using/linux-programs.md) says what the built programs do on a running system.

Continued in [Host tools: Market](host-tools-market.md).

## See also

- [Build NONOS](README.md)
- [Make targets](make-targets.md)
- [The Nix flake](nix-flake.md)
- [The seal](seal.md)
- [CI](ci.md)
- [Reproducible builds](reproducible-builds.md)
- [Tests and proofs](../contributing/tests-and-proofs.md)
- [Checking the security claims yourself](../security/checking-the-claims.md)
- [Signing and publisher keys](../userland/signing-and-publisher-keys.md)
- [The Linux personality](../userland/linux-personality.md)
- [Storage drivers](../drivers/storage/README.md)
