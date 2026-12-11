# nsh in the server profile: the twin and the client

Steps 6 to 8 of [the server runbook](nsh-server-runbook.md): the development twin, what the client says, and what has been run.

## 6. The development twin (test image)

Build the development twin of the profile with the scratch keys CI uses, in the
copy under `target/dev/tree`; it is a test artifact, never committed,
never signed with release keys, never sealed:

```
nix develop --command python3 tools/nonos-dev-image --profile server --offline
```

or the twin of any profile with `--nsh`, which adds the two capsules. With
`--nsh`, `nsh-devkit` writes the records of a development machine to
`target/dev/nsh-records` (`roles`, `roles.anchor`, `revocations`) and the
client files to `target/dev/nsh-client`; given the request of the machine
(`--nsh-request DIR --nsh-loader HEX`), it also writes the `enrol` for
the keys of that machine. Nothing goes into the image.

Boot it with a vTPM and the 127.0.0.1-only forward; `tools/nonos-drive`
attaches the software TPM itself and walks setup by its steps:

```
tools/nonos-drive --image target/dev/tree/target/release/server-dev/nonos.img \
    --out target/dev/drive --qemu-arg=--forward --qemu-arg=2222:2222 --steps FILE
```

A development twin admits its capsules on their Merkle path alone, so the
client refuses it at PCR 14 (`[Host(Attest(PathOnly))]`) before any
credential is sent, as `nsh-vps-runbook.md` describes. The capsules of a
sealed server image are vendor-admitted, and the same client passes that
check with no exception for path-only capsules.

## 7. What the client says

| the host | `nsh` says |
|---|---|
| has no TPM | `the host turned the connection away: it has no TPM to attest with, so it serves no one; boot it with a TPM (a vTPM under QEMU)` |
| holds no enrolment or role table, or ones that do not open | `the host turned the connection away: it holds no enrolment certificate or role table yet; enrol the machine with nsh-enrol and put its records under /nonos/nsh` |
| nsh.attest did not answer now | `it is serving all the sessions it takes; try again later` |
| holds a stale revocation list | `the host refused the login: its own revocation list is out of date; ...` |
| is a development twin | `refused the host before sending any credential: PCR 14 holds capsules admitted on their path alone ...` |

Each ends with the name of the refusal in brackets and exit status 255.

Implemented in: `userland/capsule_nsh_attest/src/keys/`,
`userland/capsule_nsh_attest/src/request.rs`,
`userland/capsule_nsh_attest/src/records.rs`,
`userland/capsule_nsh_front/src/host.rs`,
`userland/capsule_nsh_front/src/session.rs`,
`userland/capsule_nsh_front/src/unready.rs`,
`userland/nsh_front_wire/src/records.rs`.

## 8. What has been run

- **The development twin on a guest (done, under TCG), 2026-11-06.** The
  image `tools/nonos-dev-image --profile server --nsh --offline` from
  the release tree, every capsule built from committed files with no identity
  file present; booted by `tools/nonos-drive` with a software TPM, 4 CPUs,
  8 GiB and `--forward 2222:2222` (QEMU ran
  `hostfwd=tcp:127.0.0.1:2222-:2222`); setup walked by keys, Amnesic, the
  route Direct (the review read `Network: direct`). The serial line read
  `[SPAWN] name=nsh.attest ... caps=0x0000000080000179` and
  `[SPAWN] name=nsh.front ... caps=0x000000000000011D`, both
  `[ZK-ATTEST] ok ... vendor`, then
  `[NSH-ATTEST] host keys made on this machine, sealed to the TPM; this boot
  keeps nothing yet, so they are kept once it does, key id 108d3b44...`.
  The store had not settled at the first ask, and nsh.attest said so and
  asked again. `nsh` against 127.0.0.1:2222 exited 255 with
  `the host turned the connection away: it holds no enrolment certificate
  or role table yet; enrol the machine with nsh-enrol and put its records
  under /nonos/nsh [Aborted(Unenrolled)]`, and the guest said
  `[NSH-FRONT] turned away: not enrolled, /nonos/nsh holds no enrol roles
  roles.anchor revocations`. Three connections back to back were each
  answered in about 20 ms, and `nsh-probe` was turned away the same way.
  An amnesic boot keeps nothing, so its keys stay in memory and no request
  is written; a machine that keeps state writes it once setup has chosen to
  keep.
- **Not run on a guest:** a machine that keeps state, its request taken off
  and its records put back, and a login that runs commands. The second
  needs the sealed server image, whose capsules are vendor-admitted; a
  development twin is refused at PCR 14 by design. On the host the same
  path is proved: `nsh_server_proofs` `devkit_cli` logs the real client in
  over TCP with records and keys made as the machine makes them.
