# Features: what the default image leaves off, and why

Every feature the default image leaves off, grouped by reason, with the features taken out and the `microkernel-*` sets; part of [Features](feature-inventory.md).

## Off, and why

### Test and development only: never in a release

| feature | why it is off | evidence |
|---|---|---|
| `nonos-dev-attest` | admits capsules on their Merkle path with no STARK proof | `compile_error!` beside `nonos-release`, `src/profile_guards.rs`; `resolve` asserts it needs loader `dev-qemu` |
| `nonos-dev-unconfined-dma`, `nonos-dev-unremapped-interrupts` | DMA with no IOMMU domain, or interrupts with no remapping | each refuses `nonos-production` and `nonos-release` (`src/memory/iommu/dev_unconfined.rs`, `dev_unremapped.rs`) |
| `nonos-attest-refusal-smoketest` | embeds four deliberately broken capsules | `compile_error!` beside `nonos-production`, `src/lib.rs` |
| `nonos-panic-proof` | panics init once the spawn plan has run, to show the halt, wipe and power-off of the panic path booted | `compile_error!` beside `nonos-production` or `nonos-release`, `src/userspace/init/injected.rs`; named in no profile, and `scripts/check_proof_features.py` holds it to the compile-only `make check-dark-features` |
| `nonos-fault-proof` | raises a kernel #UD in init once the spawn plan has run, to show the kernel branch of a CPU exception wiping and powering off booted | the same guard and the same check as `nonos-panic-proof` (`src/userspace/init/injected.rs`) |
| `nonos-capsule-shield-vectors` | Test 5, the pinned wallet vectors | `compile_error!` under `nonos-release`, `src/userspace/capsule_shield_vectors/mod.rs`; `resolve` refuses it without loader `dev-qemu` |
| `nonos-terminal-smoketest`, `nonos-image-viewer-smoketest`, `nonos-video-player-smoketest`, `nonos-ntp-smoketest`, `nonos-tool-selftest` | boot lanes that read serial markers | `Cargo.toml` comments; each pulls in `nonos-user-entry-proof`, and the NTP lane also pulls in `capsule-serial-debug` |
| `nonos-user-entry-proof` | a page-table audit before every return to user mode, which halts on failure | `Cargo.toml` comment; a cost on every user entry, for the test lanes |
| `nonos-trap-proof-sp0`, `nonos-trap-proof-kernel-abort` | aarch64 lanes that compile a deliberate exception into the boot | `Cargo.toml` comment: "a kernel built with one stops at that exception by design" |
| `nonos-bench-micro` | microbenchmarks at boot | `Cargo.toml` comment; the benchmark lane turns it on |
| `nonos-arch-preview` | brings up aarch64 and riscv64 | `src/lib.rs`: not a release target |
| `dbg-ring`, `heap-track` | a debug ring, and a spinlock and hash on every heap operation | `Cargo.toml` comments |
| `input-probe-inject`, `nonos-capsule-input-probe` | inject synthetic keystrokes, and the capsule that tests the input stack | `Cargo.toml` comments; `microkernel-input-probe` is a test marker (`markers`, `tools/nix/config.nix`) |
| `nonos-capsule-input-proof` | a test capsule that writes the first key code and pointer motion it sees to the serial console | `userland/capsule_input_proof/src/proof/markers.rs`. **Taken out of the default image by this change.** It was spawned on every boot (`spawn_plan/apps.rs`) |
| `nonos-capsule-hello` | the docs' example window | `userland/capsule_hello/README.md`. **Taken out of the default image by this change** |
| `nonos-capsule-tokio-smoke` | an async runtime test that never finishes and held about a sixth of a core | `Cargo.toml` comment on `microkernel-desktop-gui-async-gate` |
| `nonos-capsule-std-proof` | a `std` port proof, reached from the store disk | `userland/capsule_std_proof/README.md` |
| `pqc-unvetted` | SPHINCS+, NTRU and Classic McEliece, whose in-kernel implementations each fail their first full run against published vectors | `Cargo.toml` comment; `nonos-ci/check-pqc-unvetted.sh` refuses it in any default or release profile |
| `std` | host tests | never in the kernel |

### Superseded: the work is done elsewhere in the image

| feature | why it is off | evidence |
|---|---|---|
| `nonos-capsule-net-l2`, `-net-ip`, `-net-udp`, `-net-tcp`, `-net-dhcp`, `-net-dns` | `net.core` registers each of these handles itself, and the kernel never spawns the separate capsules when `net.core` is on | `spawn_legacy_stack`, `src/userspace/init/spawn_plan/network/spawn_legacy_stack.rs`; each capsule README |
| `nonos-capsule-nonos-install` | the installers that ship are `capsule_install` and `install-cli` | `userland/capsule_nonos_install/README.md` |
| `crypto-ed25519-dalek`, `crypto-curve25519` | alternative backends; the in-tree `crypto-ed25519-int` is on | `Cargo.toml` |
| `mlkem512`/`768`/`1024`, `mldsa2`/`3`/`5` | ML-DSA-65 verification, which capsule attestation uses, is always compiled. These gate only `crypto/pqc/kyber` and its re-exports | `src/crypto/pqc/mod.rs` |
| `default`, `microkernel` | aliases for the core sets | `Cargo.toml` |

### Real, but held back

| feature | why it cannot ship yet | what would let it ship |
|---|---|---|
| `nonos-capsule-net-ntp` | Not spawned beside `net.core` (`spawn_legacy_stack`). It is direct UDP to a time server, allowed only on the Direct route (`capsule_net_ntp/src/main.rs`), and its request carries the raw local clock (`sync.rs`), which fingerprints the machine. The desktop therefore has no network time sync, by design for now. | Send a random transmit timestamp in place of the clock, add a time source that crosses the anonymity networks, and spawn it beside `net.core` |
| `nonos-capsule-payment` | The meter. Every development image (loader `dev-qemu`) carries it with settle, through `marketDevFeatures` in `tools/nix/config.nix`; a release profile that asks for it fails to evaluate. the project chooses its release profile after re-signing. It also keeps `/data/meter.key` on a persistent install (`userland/capsule_payment/README.md`). | the re-sign of the project and choice |
| `nonos-capsule-driver-gpio` | Not in `capsules.json` or the mk include block. Its wire was never checked against the client. | A catalogue entry, a check of the client against the capsule, and a seal |
| `nonos-capsule-driver-intel-display` | Held until it boots on real Intel hardware. Shipped unproven, it takes over the panel on every Intel laptop. | A real-hardware boot, then add it to `microkernel-full-gui` |
| `nonos-capsule-driver-spi`, `nonos-capsule-driver-spi-hid` | The rule for the default image is that a driver whose device is absent must stay idle. These two leave at once on a machine with no SPI function (`src/userspace/init/spawn_plan/drivers_spi.rs`), and nothing in the hardware inventory classifies a device as `SerialSpi` (`src/hardware/inventory/`), so their spawn cannot be gated on presence either. A booted standard-dev image hung after another driver that exits for want of its device left (`[EXIT] code=2`, then a lock wait in `src/kernel_core/surface_registry/pin`), the case the black-desktop fix addresses. | The inventory classifying LPSS SPI functions as `SerialSpi` and the spawn gated on it, or the drivers idling without a device |
| `nonos-capsule-driver-smbus` | Booted (standard-dev, QEMU q35 with VT-d, 2026-10-24): `driver.smbus0` claimed the ICH9 SMBus function 00:1f.3. That shares an IOMMU group with the SATA controller 00:1f.2, with no ACS between them, so the IOMMU then refused AHCI (`[VT-D] refused: 00:1f.3 reaches it through 00:1f.2 without ACS; driver.smbus0 holds it`), and `driver.ahci0` gave up (status 6). On a chipset grouped the same way, carrying SMBus takes the SATA boot disk away. | Claim order or group handling that keeps the disk controller claim ahead of the SMBus one, shown on such a machine |
| `nonos-capsule-driver-ixgbe`, `nonos-capsule-driver-igc` | No QEMU device (82599, I225), so no boot has shown them working. igc came from main wired and host-tested, not signed or booted | A boot on the hardware |
| `nonos-capsule-driver-cdc-ecm`, `nonos-capsule-driver-rndis` | The `nic=usb-net` lane (the QEMU usb-net, RNDIS and CDC-ECM configurations) captured no frame from the guest: neither driver carried traffic | A lane that carries the traffic of the boot over usb-net, with a debug image to find where it stops |
| `nonos-capsule-driver-cdc-ncm`, `nonos-capsule-driver-cdc-acm`, `nonos-capsule-driver-usb-mic` | QEMU has no NCM function, its `usb-serial` is FTDI rather than ACM, and its `usb-audio` has no input, so no lane can show them working | A boot with the device, on hardware or another emulator |
| `nonos-capsule-driver-bga` | Its framebuffer map asks for `MK_MMIO_MAP_WC`, which the broker does not implement (`FLAGS_KNOWN = 0`, `src/hardware/broker/mmio/map.rs`): EOPNOTSUPP, status 6 on the `bochs-display` lane. It also matches the QEMU default `-vga std` | Write-combining MMIO in the broker (a kernel change), or the driver mapping its framebuffer uncached, then the lane again |
| `nonos-capsule-clock` | Built and sealed, but nothing in the desktop opens it (`docs/using/apps.md`: no tile anywhere). It holds TimeSet. | A launcher tile, then add it to `microkernel-desktop-offline` |
| `nonos-capsule-image-viewer` | The desktop open path has no `app.image_viewer` (`PendingApp::named`, `src/userspace/init/instance_spawn/named.rs`) | A `PendingApp` variant, then add it to `microkernel-desktop-offline` |
| `nonos-capsule-ripgrep`, `nonos-capsule-sd` | With the feature on, init runs each once at boot (`src/userspace/init/entry.rs`). They are not in the terminal tool registry. | An entry in `userland/apps.list`, generated into `src/userspace/tool_capsules/apps.rs`, in place of the boot spawn |

### Removed

| feature | why |
|---|---|
| `nonos-capsule-flacprobe` | Its kernel module and capsule were not in the tree, so the feature could not compile. Removed, with its cfg arms in `src/userspace/init/entry.rs` and `src/userspace/mod.rs` and its guarded include in `mk/20-build.mk`. |
| `sha1-legacy` | Nothing referred to it. |

## Taken out of the default image

`capsule-serial-debug` lets capsules write to the serial console. `Cargo.toml` calls it "an information-leak surface". `standard` now takes it out, as `hardened` and `airgapped` already did. The `qemu` and `dev` profiles, and the development twin of a profile, keep it for diagnosis. What changes for a person: the Terminal command `log` keeps nothing on a `standard` image (`keep`, `src/sys/serial/tail.rs`).

`proof_io` goes with it. Its proof is a serial line, and its third step needs Debug, so in an image without `capsule-serial-debug` it exits 3, a false proof failure on every boot. It is now spawned only beside that feature (`run_user_entry_proof` and `launch_final_payload`, `src/userspace/init/entry.rs`), and `microkernel-proof-io`, the lane its line is for, turns the feature on. Host-tested: `kernel_proofs` `proof_io_spawn_tests` reads the cfg around every spawn in `src/`. A mutant that drops it from the final spawn is caught.

## The `microkernel-*` sets

Ninety-one sets are named `microkernel-<x>`. Each is the core kernel plus one capsule or the capsules of one lane: the per-capsule production profiles (`microkernel-keyring`, `microkernel-driver-igb`, and the rest), the smoketests, and the building blocks of the desktop itself. They are build compositions, not features of their own. Everything they contain is accounted for above.
