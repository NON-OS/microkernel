# nsh on a NØNOS guest: the runbook

This runbook boots a NØNOS development image that serves nsh/1, and logs in
to it from another shell on the same host with the real `nsh` client: an
attested, post-quantum login into a measured boot, a command, a clean exit,
and a session record checked offline.

It is for a test machine or a VPS you control, under KVM, with a software TPM.
Everything in it uses **throwaway development keys** that anyone can rebuild
from this repository. An image built this way must never face a network you
do not control. A production nsh host is the sealed `server` profile, enrolled
with real keys from nsh-enrol: [nsh-server-runbook.md](nsh-server-runbook.md).
Every desktop release kernel refuses the two capsules
(`make check-nsh-release-refused`).

Each step says whether it has been run. A step marked *pending* has not yet
been run end to end on a booted guest. Run it, then record the result here.

## What a development guest can prove

A development image admits its capsules on their Merkle path alone
(`nonos-dev-attest`), and the kernel records each one in PCR 14 as
path-only (`src/security/capsule_measure/admit.rs`). The client refuses
any PCR 14 capsule that the root of the vendor did not admit
(`nsh_attest` `steps/capsules.rs`, the `path-only` name in
`nsh-v1-refusals.md`). So against a development guest:

- steps 1 to 4 run in full: the guest boots measured, nsh.attest quotes
  the TPM, nsh.front serves the handshake over the loopback forward, and
  nsh-probe checks the host signature and enrolment and keeps the live
  document;
- step 5 is refused at attestation, before any credential leaves the
  client, with `refused the host before sending any credential: PCR 14
  holds capsules admitted on their path alone, as a development image
  are; a release host are admitted by the vendor proof
  [Host(Attest(PathOnly))]`. That is the correct outcome: a development
  image proves nothing about which capsules run.

A login that runs commands needs an image whose capsules are admitted under
the root of the vendor, by v5 paths only the release signing ceremony
enrols. Under the session proofs (`nsh_server_proofs` `session_shell`,
`cli`) the same client logs in to the same server and runs the shell.

## What runs where

- **Host.** Linux, x86_64, with `/dev/kvm`, nix, and this checkout. The dev
  shell (`nix develop`) provides QEMU and swtpm. With no `/dev/kvm`, `nix run .#qemu`
  falls back to TCG: the first boot to setup takes tens of minutes, so give
  each wait in a drive script room, and the client `--handshake 300`.
- **Guest.** the development twin of the `qemu` profile, with `nsh.front` (holds
  Network, listens on TCP 2222) and `nsh.attest` (holds AttestRead, answers
  the challenge of each handshake with the TPM-quoted attestation document). See
  `nsh-front-devkit.md` for the split and why it exists.
- **Client.** `nsh`, from `userland/nsh_client` (features `cli,nonos`),
  run on the host. It reaches the guest through a port forward bound to the
  the loopback of the host.

## The steps

| Page | Steps |
|---|---|
| [Build and boot](nsh-vps-runbook-build-and-boot.md) | Steps 1 and 2: build the development image that serves nsh/1, and boot it under QEMU with a software TPM. |
| [Probe the live guest](nsh-vps-runbook-probe.md) | Steps 3 and 3a: probe the live guest with `nsh-probe`, then run the real client up to its first refusal. |
| [Enrol, log in, check the record](nsh-vps-runbook-enrol-and-log-in.md) | Steps 4 to 6: enrol the guest and boot again, log in, and check the session record offline. |
| [What has been run](nsh-vps-runbook-runs.md) | The runs of this runbook on booted guests, step by step, with what each one showed. |
