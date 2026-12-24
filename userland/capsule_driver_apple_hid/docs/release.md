# capsule_driver_apple_hid: release

This page covers the release target, the release evidence, the release
checklist, explicit non-goals today, and verification.

## Release target

```text
driver.apple_hid0 -> kernel input ring -> input_router -> compositor / apps
```

No release carries it. It is in the aarch64 desktop alone, a development
image (`CAPSULE_ARCH` and `CAPSULE_DEV_ONLY` in `Capsule.mk`), and an x86_64
kernel does not compile with its feature.

## Release evidence

`apple_hid_proofs` runs the driver against the relay of the kernel and a
model of a keyboard and a trackpad. `apple_proofs` covers the relay and the call.
`kernel_proofs` covers the held table, the capabilities and the spawn. None of
it ran on a Mac.

## Release checklist

- On an Apple silicon Mac: the descriptor of the keyboard is read, a key held
  comes up once let go, and a key held as MTP goes down does not stick.
- On the same Mac, with its firmware: the pointer follows a finger, two scroll,
  a click lets go with the last finger, and a resting palm moves nothing.
- The consent screen of the kernel is told which driver is that of this
  keyboard, or it takes no answer from it.

## Explicit non-goals today

No gesture of three fingers, no haptics, no output report (the Caps Lock light), no key of a vendor page
(Fn), and no keyboard that reports a bit for each key.

## Verification

Static gate: `nonos-ci/run-static-checks.sh`.
Proofs: `cargo test --manifest-path userland/apple_hid_proofs/Cargo.toml` and
`cargo test --manifest-path userland/kernel_proofs/Cargo.toml`.
