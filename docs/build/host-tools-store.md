# Host tools: store and packages

The host tools that write and check the file store, pack capsules, and pack and build Linux programs; part of [Host tools](host-tools.md).

## Store and packages

| tool | what it does | run by | example |
|---|---|---|---|
| `tools/nonos-store-pack` | writes the store into an existing image in place: a `NONOSTR1` header, 128-byte table entries and 512-byte aligned payloads, each with a 128-bit FNV-1a digest (`MAGIC`, `tools/nonos-store-pack:5-14`); it refuses a store over 512 entries, 96 MiB loaded or 20 MiB streamed, which the system would refuse whole (`MAX_ENTRIES`, `tools/nonos-store-pack:58-86`) | the seal (`STORE_LBA`, [`tools/nonos_seal/media.py:29-38`](../../tools/nonos_seal/media.py#L29-L38 "STORE_LBA")) and the make build, for the QEMU disk (`NONOS_STORE_ENTRIES`, [`mk/40-boot-disk.mk:193-198`](../../mk/40-boot-disk.mk#L193-L198 "NONOS_STORE_ENTRIES")) and the stick (`USB_IMG`, [`mk/21-usb-image.mk:26`](../../mk/21-usb-image.mk#L26 "USB_IMG")) | `python3 tools/nonos-store-pack --image disk.img --lba 256 --entry /Documents/a.txt=a.txt` |
| `tools/nonos-store-check` | reads the store of an image or a stick by the rules of the [file store](../overview/glossary-dma-pool.md#file-store) itself, entry by entry, says what it would stage and what it would refuse, and exits 0 only for a store it stages whole (`STORE_BASE_LBA`, `tools/nonos-store-check:17-42`) | by hand | `python3 tools/nonos-store-check target/release/standard/nonos.img` |
| `tools/nonos-pack` | a Rust program that packs a capsule [manifest](../overview/glossary-linux-personality.md#manifest), ELF, [NONOS ID certificate](../overview/glossary-linux-personality.md#nonos-id-certificate) and [attestation trailer](../overview/glossary-amnesic-boot.md#attestation-trailer) into one `.nonos` file with the magic `NOS1`, signed with Ed25519 and ML-DSA-65 [publisher](../overview/glossary-peer-list.md#publisher) seeds (`MAGIC`, [`tools/nonos-pack/src/container/types.rs:68`](../../tools/nonos-pack/src/container/types.rs#L68 "MAGIC")); `unpack` writes the four parts to a folder without checking them, and `verify` checks both signatures against the publisher keys in the certificate of the package itself, not that certificate against the trust anchor (`verify`, [`tools/nonos-pack/src/sign/verify.rs:27-48`](../../tools/nonos-pack/src/sign/verify.rs#L27-L48 "verify")) | built by the make build (`NONOS_PACK_BIN`, [`mk/20-build.mk:600-603`](../../mk/20-build.mk#L600-L603 "NONOS_PACK_BIN")) and by the flake as `host-nonos-pack`; `tools/nonos-app pack` calls it | `nonos-pack verify --in app.nonos` |
| `tools/nonos-linux-pack` | reads the ELF of a program for its interpreter and its `DT_NEEDED` libraries, resolves each inside a sysroot, and prints the entries for `nonos-store-pack`, or hands them to it with `--image`; a library it cannot find fails the run ([`tools/nonos_linux_pack/__init__.py:24-32`](../../tools/nonos_linux_pack/__init__.py#L24-L32 "DT_NEEDED")). `syscalls --from-log LOG...` prints the set the runs of the project measured, from the nonos.prove `[PROVE] syscall buckets ok=` lines, as the `calls=` of policies.txt, with exit and exit_group in and bucket 512 out (`tools/nonos_linux_pack/syscalls.py`). `policy` writes a market release 256-byte guest_policy from the program, its services, that set, an optional destination list, and the publisher key, app and release names, which give listing_id and release_id by the rule of marketplace_abi; it refuses a set that is not market ready and signs nothing (`tools/nonos_linux_pack/policy_cli.py`) | by hand, and by `nonos-linux-fetch` to learn what is missing (`missing`, `tools/nonos-linux-fetch:112-125`) | `python3 tools/nonos-linux-pack --sysroot target/alpine --program usr/bin/jq` |
| `tools/nonos-linux-fetch` | reads the Alpine package index, installs into the sysroot each package that provides a missing library, and repeats until the closure is whole (`MIRROR`, `tools/nonos-linux-fetch:17-41`) | by hand | `python3 tools/nonos-linux-fetch --sysroot target/alpine --package jq --program usr/bin/jq` |

### Check a store the way the system reads it

`nonos-store-check` applies the rules the file store applies at boot: the header magic and version, at most 512 entries, every extent between the end of the table and sector 245,760, a name the file store accepts, the two budgets in table order, and the digest of every loaded entry that carries one (`STORE_END_LBA`, `tools/nonos-store-check:17-49`). Any refusal is what the file store reports as store status 14, entries left out. Two tests hold the limits of both store tools to those of the disk map (`the_store_packer_writes_the_container_the_map_describes`, [`userland/nonos_disk_map/tests/host_tools_agree.rs:29-41`](../../userland/nonos_disk_map/tests/host_tools_agree.rs#L29-L41 "the_store_packer_writes_the_container_the_map_describes"), and `the_store_checker_reads_by_the_maps_limits`, [`userland/nonos_disk_map/tests/host_tools_agree.rs:49-58`](../../userland/nonos_disk_map/tests/host_tools_agree.rs#L49-L58 "the_store_checker_reads_by_the_maps_limits")). No flake check, workflow or make target runs them, and they were not run on this tree.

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

The first check marks the entry `ok`, ends with `loaded 6 of 100663296 bytes, streamed 0 of 20971520; 0 refused` and exits 0. The second marks the same entry `REFUSED` with `(its digest does not match its bytes)`, ends with `vfs would report store status 14` and exits 1.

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
| `tools/nonos-linux-userland-build`, with one recipe per program in `tools/linux-userland` | builds one program from its upstream source, held to the sha256 `tools/nix/sources.txt` pins (`fetch`, `tools/nonos-linux-userland-build:48-65`), as a static x86-64 Linux binary, stripped: C programs against musl with the pinned zig, non-PIE (`CFLAGS`, `tools/nonos-linux-userland-build:67-72`), Rust programs such as `rg` with cargo, linked by that zig (`crate_build`, [`tools/linux-userland/lib/crate.sh:12-49`](../../tools/linux-userland/lib/crate.sh#L12-L49 "crate_build")), and `gojq` with Go, cgo off (`CGO_ENABLED`, [`tools/linux-userland/gojq.sh:62`](../../tools/linux-userland/gojq.sh#L62 "CGO_ENABLED")); `NONOS_SRC_CACHE` keeps the downloads (`tools/nonos-linux-userland-build:25-35`) | the flake, one package per program (`programs`, [`tools/nix/default.nix:102`](../../tools/nix/default.nix#L102 "src")), and the make build (`LINUX_USERLAND_TOOLS`, [`userland/linux_userland/Userland.mk:11-19`](../../userland/linux_userland/Userland.mk#L11-L19 "LINUX_USERLAND_TOOLS")) | `nix build .#linux-sqlite3` |
| `tools/nonos-busybox-build` | builds the Linux personality BusyBox 1.36.1 from its pinned sha256 with the committed config, static against musl (`VERSION`, `tools/nonos-busybox-build:37-51`) | the flake package `busybox`, and the `busybox-source` check, which compares it with the committed `busybox.elf` (`busybox`, [`tools/nix/checks.nix:595-596`](../../tools/nix/checks.nix#L595-L596 "busybox")); that check failed in the run of 6 October 2026, when the runner could not download the pinned Zig compiler ([CI state](ci-state.md#state-of-the-checks-on-6-october-2026)) | `nix build .#busybox` |
| `tools/nonos-zig` | prints the path of the pinned zig 0.16.0 from `NONOS_ZIG`, and refuses outside the flake (`tools/nonos-zig:15-27`) | `nonos-linux-userland-build` (`zig`, `tools/nonos-linux-userland-build:34`) | `nix develop --command tools/nonos-zig` |
| `tools/nonos-cmake` | prints the path of the pinned cmake 4.4.3 from `NONOS_CMAKE`, which configures llama.cpp, and refuses outside the flake (`tools/nonos-cmake:15-26`) | the `qwenchat` recipe (`cmake`, [`tools/linux-userland/qwenchat.sh:20`](../../tools/linux-userland/qwenchat.sh#L20 "cmake")) | `nix develop --command tools/nonos-cmake` |
| `tools/nonos-python-stdlib-zip` | writes the CPython standard library as `python312.zip`, sources with unchecked hash-based bytecode, without the tests, Tk, IDLE and pip, with fixed dates and paths (`main`, `tools/nonos-python-stdlib-zip:14-67`) | the `python` recipe (`nonos-python-stdlib-zip`, [`tools/linux-userland/python.sh:168`](../../tools/linux-userland/python.sh#L168 "python")) | `python3 tools/nonos-python-stdlib-zip SRC BUILD_ROOT REPO_ROOT OUT` |

Run outside the flake on this tree, `tools/nonos-zig` printed `nonos-zig: the pinned zig comes from the flake; run this inside nix develop` and exited 1. [Linux programs](../using/linux-programs.md) says what the built programs do on a running system.

Continued in [Host tools: Market](host-tools-market.md).
