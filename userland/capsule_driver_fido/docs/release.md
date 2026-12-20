# capsule_driver_fido: release, hardware bring-up and verification

This page covers the release target, the release evidence and checklist, the real hardware bring-up checklist, and how the capsule is verified.

## Release target

USB FIDO2 keys for one client the project names: the WebAuthn of a browser, or
an SSH agent with `sk-` keys.

## Release evidence

`fido_proofs` covers the key finding, the reports a request goes out in,
the channel INIT (nonce, broadcast refused, silence), and the request in
flight (keep-alives, answers across reports, errors, broken sequences,
quiet and abandoned requests). The application reader is covered in
`usb_proofs`, interrupt OUT in `xhci_proofs`, the held table in
`kernel_proofs`. No boot yet.

## Release checklist

- Open: who may hold driver.fido0.
- Signed as a separate step and added to the features of an image.
- A boot with a key; QEMU `u2f-passthru`/`u2f-emulated` (as recalled,
  unverified) speak CTAP1 only, so they are no test of this.

## Real hardware bring-up checklist

- authenticatorGetInfo (04h) answered with no touch.
- makeCredential: keep-alive 2 until touched, then the answer.
- CANCEL while it waits: the cancel status of the key comes back.

## Verification

Static gate: `nonos-ci/run-static-checks.sh`.
Proofs: `(cd userland/fido_proofs && cargo test --release)`, with
`usb_proofs`, `xhci_proofs` and `kernel_proofs`.
