# nsh on a NØNOS guest: build and boot

Steps 1 and 2: build the development image that serves nsh/1, and boot it under QEMU with a software TPM. Part of [the runbook](nsh-vps-runbook.md), which says what a development guest can prove and what runs where.

## 1. Build the image (pending)

```
nix develop --command python3 tools/nonos-dev-image --profile qemu --nsh
```

`--nsh` works in the throwaway copy under `target/dev/tree` only
([`tools/nonos_dev_image/paths.py:29`](../../tools/nonos_dev_image/paths.py#L29 "TREE"), [`tools/nonos_dev_image/devkit.py:46-58`](../../tools/nonos_dev_image/devkit.py#L46-L58 "nsh")):

- adds `nonos-capsule-nsh-front` and `nonos-capsule-nsh-attest` to the
  copy `nonos.toml` features ([`tools/nonos_dev_image/devkit.py:29`](../../tools/nonos_dev_image/devkit.py#L29 "NSH_FEATURES"), [`tools/nonos_dev_image/features.py:39-45`](../../tools/nonos_dev_image/features.py#L39-L45 "add_features"));
- runs the devkit once, which makes fresh keys from the OS generator
  ([`userland/nsh_server_proofs/src/kit/devkit/fresh.rs:17-19`](../../userland/nsh_server_proofs/src/kit/devkit/fresh.rs#L17-L19 "keys")) and
  writes the records of a development machine to `target/dev/nsh-records`
  (`roles`, `roles.anchor`, `revocations`) and the matching client files to
  `target/dev/nsh-client`: `user.secret`, `authority.public`, `grant`
  ([`tools/nonos_dev_image/devkit.py:30-31`](../../tools/nonos_dev_image/devkit.py#L30-L31 "NSH_RECORDS"), [`userland/nsh_server_proofs/src/kit/devkit/files.rs:49-55`](../../userland/nsh_server_proofs/src/kit/devkit/files.rs#L49-L55 "records"), [`userland/nsh_server_proofs/src/kit/devkit/files.rs:68-77`](../../userland/nsh_server_proofs/src/kit/devkit/files.rs#L68-L77 "client")). Every
  run makes new keys, so always use the client files of the same run as the
  records.

Nothing is baked into the image ([`tools/nonos_dev_image/devkit.py:49-50`](../../tools/nonos_dev_image/devkit.py#L49-L50 "baked")). The guest makes its own host keys at its
first boot, seals them to its TPM, and writes its enrolment request under
`/nonos/nsh` (nsh-server-runbook.md, section 3;
[`userland/capsule_nsh_attest/src/said.rs:59`](../../userland/capsule_nsh_attest/src/said.rs#L59 "Made"), [`userland/capsule_nsh_attest/src/said.rs:68`](../../userland/capsule_nsh_attest/src/said.rs#L68 "Request")); until it holds its records
nsh.front turns each connection away with `UNENROLLED`
([`userland/capsule_nsh_front/src/unready.rs:54-55`](../../userland/capsule_nsh_front/src/unready.rs#L54-L55 "Missing")). The revocation list
the devkit writes is fresh for one day (the role table limit), so put it
on the machine no more than a day before the login
([`userland/nsh_server_proofs/src/kit/devkit/make.rs:30-31`](../../userland/nsh_server_proofs/src/kit/devkit/make.rs#L30-L31 "table"), [`userland/nsh_roles/src/policy/mod.rs:43`](../../userland/nsh_roles/src/policy/mod.rs#L43 "MAX_REVOCATION_AGE_MS")).

On a machine that reaches neither the NONOS package mirror nor the source
recipes' content (DarkFi, SimpleX), add `--offline`: the copy nonos.toml
then names no package mirror and no source recipes, as a test image does,
and its Marketplace lists no Linux tool ([`tools/nonos_dev_image/cli.py:43-45`](../../tools/nonos_dev_image/cli.py#L43-L45 "offline")). nsh needs neither.

The image is `target/dev/tree/target/release/qemu-dev/nonos.img`
([`tools/nonos-dev-image:51`](../../tools/nonos-dev-image#L51 "attr"), [`tools/nonos-dev-image:95`](../../tools/nonos-dev-image#L95 "img")).

## 2. Boot it (run, under TCG)

```
nix run .#qemu -- --image target/dev/tree/target/release/qemu-dev/nonos.img \
    --tpm --headless --serial target/qemu/serial.log --forward 2222:2222
```

- `--tpm` attaches a software TPM whose state is kept from boot to boot
  (`target/qemu`), so the attestation key and the measured PCRs stay the same
  across boots. `--fresh` makes a new TPM, and the enrolment below has to be
  made again ([`tools/nonos_qemu/tpm.py:42-46`](../../tools/nonos_qemu/tpm.py#L42-L46 "start"), [`tools/nonos_qemu/x86.py:101`](../../tools/nonos_qemu/x86.py#L101 "swtpm")).
- `--forward 2222:2222` adds `hostfwd=tcp:127.0.0.1:2222-:2222`: the guest
  listener is reachable from this host only ([`tools/nonos_qemu/machine.py:176`](../../tools/nonos_qemu/machine.py#L176 "hostfwd")). Do not use make
  `QEMU_NET_MODE=hostfwd`: it binds every interface and already takes host
  port 2222 for the guest port 22.
- Set the network of the guest to Direct. net.sockets opens a listener only on
  the Direct route; under Nym or Tor nsh.front never listens
  ([`userland/capsule_net_sockets/src/server/handlers/listen_route.rs:28-33`](../../userland/capsule_net_sockets/src/server/handlers/listen_route.rs#L28-L33 "listen_route")).
- Watch the serial log for nsh.attest and then nsh.front coming up in the
  network spawn plan ([`src/userspace/init/spawn_plan/network/spawn_nsh.rs:17-19`](../../src/userspace/init/spawn_plan/network/spawn_nsh.rs#L17-L19 "nsh")).

On a shared machine, stop only your own QEMU: note its pid when it starts,
and `kill` that pid. `pkill -f qemu-system-x86_64` stops every QEMU on the
machine.
