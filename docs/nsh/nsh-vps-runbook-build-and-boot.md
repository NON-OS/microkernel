# nsh on a NØNOS guest: build and boot

Steps 1 and 2: build the development image that serves nsh/1, and boot it under QEMU with a software TPM. Part of [the runbook](nsh-vps-runbook.md), which says what a development guest can prove and what runs where.

## 1. Build the image (pending)

```
nix develop --command python3 tools/nonos-dev-image --profile qemu --nsh
```

`--nsh` works in the throwaway copy under `target/dev/tree` only:

- adds `nonos-capsule-nsh-front` and `nonos-capsule-nsh-attest` to the
  copy `nonos.toml` features;
- runs the devkit once, which makes fresh keys from the OS generator and
  writes the records of a development machine to `target/dev/nsh-records`
  (`roles`, `roles.anchor`, `revocations`) and the matching client files to
  `target/dev/nsh-client`: `user.secret`, `authority.public`, `grant`. Every
  run makes new keys, so always use the client files of the same run as the
  records.

Nothing is baked into the image. The guest makes its own host keys at its
first boot, seals them to its TPM, and writes its enrolment request under
`/nonos/nsh` (nsh-server-runbook.md, section 3); until it holds its records
nsh.front turns each connection away with `UNENROLLED`. The revocation list
the devkit writes is fresh for one day (the role table limit), so put it
on the machine no more than a day before the login.

On a machine that reaches neither the NONOS package mirror nor the source
recipes' content (DarkFi, SimpleX), add `--offline`: the copy nonos.toml
then names no package mirror and no source recipes, as a test image does,
and its Marketplace lists no Linux tool. nsh needs neither.

The image is `target/dev/tree/target/release/qemu-dev/nonos.img`.

## 2. Boot it (run, under TCG)

```
nix run .#qemu -- --image target/dev/tree/target/release/qemu-dev/nonos.img \
    --tpm --headless --serial target/qemu/serial.log --forward 2222:2222
```

- `--tpm` attaches a software TPM whose state is kept from boot to boot
  (`target/qemu`), so the attestation key and the measured PCRs stay the same
  across boots. `--fresh` makes a new TPM, and the enrolment below has to be
  made again.
- `--forward 2222:2222` adds `hostfwd=tcp:127.0.0.1:2222-:2222`: the guest
  listener is reachable from this host only. Do not use make
  `QEMU_NET_MODE=hostfwd`: it binds every interface and already takes host
  port 2222 for the guest port 22.
- Set the network of the guest to Direct. net.sockets opens a listener only on
  the Direct route; under Nym or Tor nsh.front never listens.
- Watch the serial log for nsh.attest and then nsh.front coming up in the
  network spawn plan.

On a shared machine, stop only your own QEMU: note its pid when it starts,
and `kill` that pid. `pkill -f qemu-system-x86_64` stops every QEMU on the
machine.
