# Boot 3: the store proof and gpg after the prlimit fix

- **Run:** `make dev-image PROFILE=standard` of the 0.9.3 tree with the prlimit fix and the 30 s prove wait of the store, plus four recipes (gpg, yara, curl, wget). Throwaway keys. QEMU (TCG), 8 GiB, 4 vCPUs, `intel-iommu` and the usb-tablet lane, a fresh disk, an amnesic session; packages from `tools/nonos-mirror-relay` with 24 pins. 27 October 2026.

## The proof of a run

- age encrypted `/etc/passwd`, status 0; the proof was then asked in the Marketplace.
- `[STORE-PROVE] failed: linux.age, -110`: the store gave up at 30 s and the job printed its buckets 26 s later, after claiming a 2816 MiB heap. The store now waits 180 s. The buckets line is the measured set of that run, not a verdict.

## gpg

- `gpg ... -c` reports `error running '/usr/bin/gpg-agent': probably not installed`, status 2: the Alpine gpg does not pull gpg-agent. Decryption works: `encrypted with 1 passphrase`, the plaintext, status 0. The core-dump refusal of boot 2 is gone.

## monero

- The install took over an hour (24.7 MB through the development mirror, with the prove job beside it). Commands typed before `[LINUX] installed` were answered that the program does not run yet, which is correct; the message now says "still being installed".
