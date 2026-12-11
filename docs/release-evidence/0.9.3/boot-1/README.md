# Boot 1: the Standard development image with nine Linux recipes

- **Run:** `make dev-image PROFILE=standard` of the 0.9.3 tree, built with nine catalogue security recipes (28 catalogue apps, each with its guest policy) and sealed with throwaway keys. QEMU (TCG), 8 GiB, 4 vCPUs, `intel-iommu`, a fresh disk, driven step by step by `tools/nonos-drive`. Packages came from `tools/nonos-mirror-relay` on the QEMU host, which held all 28 pins. 27 October 2026.
- **Setup:** 13 steps, with "Also software installed here" at step 11; the desktop came up (`desk.png`).

## age

- **Install:** `[LINUX-INSTALL] started, in its release box linux.age`, the package fetched through the relay and checked against its pin, then `[LINUX] installed`. A first attempt failed because the relay ran without `b3sum`; the relay now refuses to start without it.
- **Workload:** three runs, each exit status 0: encrypt `/etc/passwd` with a passphrase, decrypt it again, and `age --version` (1.2.1). Each run printed `policy bound: from=market ... mask=0x108 FILES_HOME TTY`.
- **Found:** the passphrase was echoed in the scrollback, because only canonical mode reached the Terminal when the program turned echo off. The prompt that age writes to `/dev/tty` was not shown. Both are tracked against the Terminal.

## The proof of a run

- The Marketplace offered "Prove how age ran?". The proof failed: `[STORE-PROVE] failed: linux.age, -110`, because the store gave up after 2 s while the prove job went on and used the run up. The store now waits 30 s.

## After the proof

- The queued installs of jq, openssl, ripgrep and sqlite were refused correctly (`the image carries it`); those four recipes are dropped.
- Every later install failed with `no package index`: net.sockets and vfs_pool stopped answering in time (`[DIAG] ipc.call unanswered`) while the prove job ran. The cause, the job, the anonymity retry loop or host load, is not settled by this run.

## Screenshots

`desk.png`.
