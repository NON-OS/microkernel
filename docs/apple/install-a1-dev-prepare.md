# Installing the A1 stage: steps 1 to 3

This page covers the work on the build host, the one-time preparation in
macOS, and adding the NONOS volume.

## 1. On the build host

From the commit under test, in the repository (the target is
[`mk/20-build.mk:1889`](../../mk/20-build.mk#L1889 "nonos-mk-apple-stage1"), its output [`mk/20-build.mk:1901`](../../mk/20-build.mk#L1901 "APPLE_STAGE1_OUT")):

    nix develop -c make nonos-mk-apple-stage1 \
        SIGNING_KEY=<scratch seed> KERNEL_MLDSA65_PUB=<scratch .pub> \
        KERNEL_MLDSA65_KEY=<scratch .seed> ARM_KERNEL_ATTEST_ROOT_BIN=<scratch 32 bytes> \
        APPLE_ROLLBACK_FLOOR=0

`APPLE_ROLLBACK_FLOOR` must be named, and the build stops without it
([`build.rs:60`](../../nonos-apple-stage1/build.rs#L60 "named")). 0 admits every signed kernel and is for
this lab stage only ([rollback.md](rollback.md)). Then the keys that sign
the boot object, and its signature:

    mkdir a1 && head -c 32 /dev/urandom > a1/ed25519.seed
    capsule-sign keygen --alg mldsa65 --out a1/mldsa65
    sign-kernel --boot-object --key a1/ed25519.seed \
        --mldsa65-key a1/mldsa65.seed --mldsa65-pub a1/mldsa65.pub \
        -i target/apple-stage1/boot.bin -o a1/boot.bin.sig \
      | sed -n 's/^Public Key (hex): //p' \
      | python3 -c 'import sys; sys.stdout.buffer.write(bytes.fromhex(sys.stdin.read().strip()))' \
      > a1/ed25519.pub
    cp target/apple-stage1/boot.bin a1/
    shasum -a 256 a1/boot.bin
    git archive --format=tar.gz -o a1/nonos-src.tar.gz HEAD

`capsule-sign` is a `nonos-sign` binary ([`Cargo.toml:21`](../../nonos-sign/Cargo.toml#L21 "capsule")) and `sign-kernel` is
`nonos-bootloader/tools/sign-kernel` (`--boot-object`,
[`args.rs:49`](../../nonos-bootloader/tools/sign-kernel/src/args.rs#L49 "boot_object")). Copy `boot.bin`, `boot.bin.sig`,
`ed25519.pub`, `mldsa65.pub` and `nonos-src.tar.gz` to the Mac, on a USB
drive or by any other means, and write down the SHA-256. The two `.seed` files stay on the build host.

## 2. On the Mac, in macOS, once

1. Install the Apple command line tools: `xcode-select --install`. A dialog
   asks to install the tools: Install, then Agree.
2. Install Rust for this user: `curl --proto '=https' -sSf https://sh.rustup.rs | sh`.
   It asks how to proceed: 1, the default. Then open a new terminal.
3. The five files may sit in any folder: a USB drive mounted at
   `/Volumes/A1`, or a copy such as `~/Desktop/A1`. Name it once, then
   unpack the source and build the development installer:

        A1=~/Desktop/A1
        mkdir ~/nonos-a1 && tar xzf "$A1/nonos-src.tar.gz" -C ~/nonos-a1
        cd ~/nonos-a1/tools/nonos-install-mac
        NONOS_TRUST_ANCHOR_PUBKEY="$A1/ed25519.pub" \
        NONOS_MLDSA65_PUBKEY="$A1/mldsa65.pub" \
        SDKROOT=$(xcrun --sdk macosx26.5 --show-sdk-path) \
            cargo build --release --features dev-trust

   `SDKROOT` must name the macOS 26.5 SDK. With the macOS 27 beta SDK
   selected, the link fails with `unknown architecture arm64e.x1`. Use
   `~/nonos-a1`, never `~/nonos`, which may already hold another build
   source (those of the partition installer).

The installer is `~/nonos-a1/tools/nonos-install-mac/target/release/nonos-install-mac`;
the steps below run it from that folder. Its log is
`~/Library/Logs/nonos-install-mac.log` ([`main.rs:100`](../../tools/nonos-install-mac/src/main.rs#L100 "path")); keep it with the run. It
records what it makes twice, in `~/Library/Application Support/NONOS/`
([`main.rs:102`](../../tools/nonos-install-mac/src/main.rs#L102 "state")) and in the root copy,
`/private/var/db/nonos-install/install-record.txt` ([`ROOT_RECORD`](../../tools/nonos-install-mac/src/records.rs#L20 "ROOT_RECORD")), and
acts only when the two are the same record, or when a run killed between the
two writes left the root copy ahead ([`ahead`](../../tools/nonos-install-mac/src/records.rs#L55 "ahead"); [`records.rs:5`](../../tools/nonos-install-mac/src/records.rs#L5 "record")).

## 3. Add the NONOS volume

First confirm the backup finished: System Settings, General, Time Machine
shows the time of the latest backup, and `tmutil latestbackup` prints its path.
`prepare` stops without one ([`guard.rs:84`](../../tools/nonos-install-mac/src/guard.rs#L84 "NoBackup")).

What this step changes on disk: it adds one empty APFS volume, `NONOS`,
to the container macOS runs from, and writes the install record (in
`~/Library/Application Support/NONOS/` and
`/private/var/db/nonos-install/`). Nothing else: no existing volume is
resized, renamed or written ([`guard.rs:96`](../../tools/nonos-install-mac/src/guard.rs#L96 "addVolume")). To undo it before step 4, run
`sudo target/release/nonos-install-mac uninstall`, which removes exactly
that volume and empties both copies of the record ([`flow_uninstall.rs:60`](../../tools/nonos-install-mac/src/flow_uninstall.rs#L60 "save")).

    cd ~/nonos-a1/tools/nonos-install-mac
    sudo target/release/nonos-install-mac prepare

`sudo` asks for the password of this user. The installer prints the red banner,
the volume group macOS runs from, whether Time Machine has a completed
backup, and the APFS volumes before; it adds `NONOS` and prints the volumes
after ([`flow_prepare.rs:20-36`](../../tools/nonos-install-mac/src/flow_prepare.rs#L20-L36 "log")). Note both lists.
