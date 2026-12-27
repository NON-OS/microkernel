# capsule_prove

`capsule_prove` is nonos.prove, the anonymous device proof. On the booted OS it proves to a
verifier that this machine started from an enrolled bootloader, runs an enrolled kernel and is an
enrolled device, without saying which bootloader, which kernel or which device. The proof is
`nonos-device-attest`, built without std and proven on one core. It is `no_std` and built on
`nonos_app_skeleton`.

## Role

The capsule has two halves:

- **`src/assemble/`, the pure half.** It never calls the kernel. From the request of the verifier, the
 registry transcript, the `MkBootSlots` record, the EK answers and the 32-byte secret, it builds
 the `Statement` and the `Witness`, or it returns the `Refusal` that names the failed invariant.
 It also writes and reads the output file. `userland/prove_proofs` mounts these files as they
 ship.
- **`src/app/`, the window.** It calls the kernel and runs one step per tick, so each step shows
 before the next one starts.

The steps, in order:

1. **Memory.** The heap is sized in `_start`, before the first allocation
 (`src/app/memory.rs`). The machine must have `HEAP_MIB + SPARE_MIB` (3072 MiB) free, as
 `MkProcStat` header reports it. The prover peaks near 2.6 GB. Below that floor the window
 says so and asks the TPM for nothing.
2. **The request.** The window reads `/prove.request` and shows the verifier and the window,
 and that a proof needs about 3 GB of free memory (`src/app/floor.rs`). Nothing more happens
 until the person presses Enter.
3. **The registry.** The window reads `/registry.transcript`, gets the EK public area
 (P-256 first, then RSA 2048) and runs `enrolled`. That function recomputes the registry, holds
 its root to the one in the request, and finds this device by `ek_id`. The transcript and the
 registry are then dropped.
4. **The boot slots.** The window calls `MkBootSlots` and reads the record with the reader of libc.
5. **The secret.** The window calls `MkDeviceSecret` last, then runs `assemble`. The secret
 buffer is wiped inside this step.
6. **The proof.** It uses 64 bytes from `crypto_random`. The step is refused when the kernel has
 no entropy. The entropy and the witness are wiped as soon as `prove` returns.
7. **The check.** The output is encoded, read back with `decode`, and checked with `verify`
 against the statement read back. What is saved is exactly what was checked.
8. **Saving.** The output goes to `/proof-<16 hex>` on the data volume. The name is the first
 eight bytes of its SHA-256.

## Trying it alone

A person can check a proof of their own device with the tools in this tree, without a verifier
company, once the window has two files:

- `/prove.request`, the request (`src/assemble/request.rs`): a window, a nonce of four field words
  they choose, the device root they accept and a verifier id they name. Nothing on the device
  writes this file today: no app makes one, and the shell's `prove` builtin is not wired.
- `/registry.transcript`, a registry with this device enrolled by its EK. Nothing on the device
  builds one for a person alone today.

With both, the window proves and saves `/proof-<16 hex>`. The check is local, on any computer with
this tree: `nonos-proof-verify device --nonce HEX /proof-<16 hex>`, with `--boot-root` and
`--kernel-root` to hold the roots to files. The prover needs about 3 GB of free memory, which the
window states before Enter.

## Parts

- [Capabilities, files, how the device is keyed, and refusals](docs/files.md)

## Build and test

```sh
cd userland/capsule_prove
cargo check --release --target../x86_64-nonos-user.json \
 -Zbuild-std=core,alloc -Zbuild-std-features=compiler-builtins-mem
cd../prove_proofs && cargo test
```

Run them inside `nix develop`, which supplies the pinned nightly. `nix flake check` runs
`prove_proofs` as `proofs-prove_proofs`. Both build against `nonos-device-attest`, which takes the
no_std prover from STARKs main at the commit the flake `starks` input locks (`a41bb8b` at the
time of writing). The stripped release ELF was about 1.7 MB when it was built against `be00975`.

## Image and status

The feature `nonos-capsule-prove` is in `microkernel-desktop-offline`, so every desktop image
carries it. The kernel spawns it on demand only, one instance at a time. The device anonymity proof is built: a real proof has been made and verified on
the host, and the device secret has run on swtpm.

See [the device proof page](../../docs/security/checking-the-claims-attestation-proofs.md).
