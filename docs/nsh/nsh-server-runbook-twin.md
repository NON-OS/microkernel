# nsh in the server profile: the twin and the client

Steps 6 to 8 of [the server runbook](nsh-server-runbook.md): the development twin, what the client says, and what has been run.

## 6. The development twin (test image)

Build the development twin of the profile with the scratch keys CI uses, in the
copy under `target/dev/tree` ([`tools/nonos_dev_image/paths.py:29`](../../tools/nonos_dev_image/paths.py#L29 "TREE"), [`tools/nonos_dev_image/trust.py:34`](../../tools/nonos_dev_image/trust.py#L34 "scratch"));
it is a test artifact, never committed, and sealed only with those throwaway
keys, never with release keys ([`tools/nonos_dev_image/trust.py:26`](../../tools/nonos_dev_image/trust.py#L26 "Never")):

```
nix develop --command python3 tools/nonos-dev-image --profile server --offline
```

or the twin of any profile with `--nsh`, which adds the two capsules
([`tools/nonos_dev_image/devkit.py:29`](../../tools/nonos_dev_image/devkit.py#L29 "NSH_FEATURES")). With
`--nsh`, `nsh-devkit` writes the records of a development machine to
`target/dev/nsh-records` (`roles`, `roles.anchor`, `revocations`) and the
client files to `target/dev/nsh-client`
([`tools/nonos_dev_image/devkit.py:30-31`](../../tools/nonos_dev_image/devkit.py#L30-L31 "NSH_RECORDS"),
[`userland/nsh_server_proofs/src/kit/devkit/files.rs:52-54`](../../userland/nsh_server_proofs/src/kit/devkit/files.rs#L52-L54 "public"));
given the request of the machine
(`--nsh-request DIR --nsh-loader HEX`), it also writes the `enrol` for
the keys of that machine ([`tools/nonos_dev_image/devkit.py:43`](../../tools/nonos_dev_image/devkit.py#L43 "enrol")). Nothing goes into the image
([`tools/nonos_dev_image/devkit.py:49`](../../tools/nonos_dev_image/devkit.py#L49 "baked")).

Boot it with a vTPM and the 127.0.0.1-only forward; `tools/nonos-drive`
attaches the software TPM itself and walks setup by its steps
([`tools/nonos_drive/machine.py:28`](../../tools/nonos_drive/machine.py#L28 "tpm"); the forward binds
127.0.0.1, [`tools/nonos_qemu/machine.py:176`](../../tools/nonos_qemu/machine.py#L176 "hostfwd")):

```
tools/nonos-drive --image target/dev/tree/target/release/server-dev/nonos.img \
    --out target/dev/drive --qemu-arg=--forward --qemu-arg=2222:2222 --steps FILE
```

A development twin admits its capsules on their Merkle path alone, so the
client refuses it at PCR 14 (`[Host(Attest(PathOnly))]`) before any
credential is sent ([`userland/nsh_client/src/nonos_refusal.rs:36`](../../userland/nsh_client/src/nonos_refusal.rs#L36 "PathOnly")),
as `nsh-vps-runbook.md` describes. The capsules of a
sealed server image are vendor-admitted, and the same client passes that
check with no exception for path-only capsules.

## 7. What the client says

The text comes from [`userland/nsh_client/src/connect/explain.rs:100`](../../userland/nsh_client/src/connect/explain.rs#L100 "Aborted"),
[`userland/nsh_client/src/connect/explain_reason.rs:30`](../../userland/nsh_client/src/connect/explain_reason.rs#L30 "Unattested") and
[`userland/nsh_client/src/connect/explain_attest.rs:60`](../../userland/nsh_client/src/connect/explain_attest.rs#L60 "PathOnly").

| the host | `nsh` says |
|---|---|
| has no TPM | `the host turned the connection away: it has no TPM to attest with, so it serves no one; boot it with a TPM (a vTPM under QEMU)` |
| holds no enrolment or role table, or ones that do not open | `the host turned the connection away: it holds no enrolment certificate or role table yet; enrol the machine with nsh-enrol and put its records under /nonos/nsh` |
| nsh.attest did not answer now | `the host ended the session: it is serving all the sessions it takes; try again later` |
| holds a stale revocation list | `the host refused the login: its own revocation list is out of date; it admits no one until it is given a fresh one` |
| is a development twin | `refused the host before sending any credential: PCR 14 holds capsules admitted on their path alone ...` |

Each ends with the name of the refusal in brackets
([`userland/nsh_client/src/connect/explain.rs:67`](../../userland/nsh_client/src/connect/explain.rs#L67 "Refused")) and exit status 255
([`userland/nsh_client/src/connect/mod.rs:72`](../../userland/nsh_client/src/connect/mod.rs#L72 "255")).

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
  An amnesic boot keeps nothing, so
  its keys stay in memory ([`userland/capsule_nsh_attest/src/keys/mod.rs:161`](../../userland/capsule_nsh_attest/src/keys/mod.rs#L161 "MadeUnkept")) and no request
  is written ([`userland/capsule_nsh_attest/src/server.rs:58`](../../userland/capsule_nsh_attest/src/server.rs#L58 "kept")); a machine that keeps state writes it
  once setup has chosen to keep.
- **Not run on a guest:** a machine that keeps state, its request taken off
  and its records put back, and a login that runs commands. The second
  needs the sealed server image, whose capsules are vendor-admitted; a
  development twin is refused at PCR 14 by design. On the host the same
  path is covered: `nsh_server_proofs` `devkit_cli` logs the real client in
  over TCP with records and keys made as the machine makes them
  ([`userland/nsh_server_proofs/src/tests/devkit_cli.rs:17-20`](../../userland/nsh_server_proofs/src/tests/devkit_cli.rs#L17-L20 "nsh"),
  [`userland/nsh_server_proofs/src/tests/devkit_cli.rs:55`](../../userland/nsh_server_proofs/src/tests/devkit_cli.rs#L55 "TcpListener")).
