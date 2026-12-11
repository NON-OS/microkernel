# nsh.front / nsh.attest: development records and the boot test

The development records, the development twin, the boot test and the boundaries of the in-guest nsh/1 host described in [the nsh.front page](nsh-front-devkit.md).

## Development records (the devkit)

The devkit makes the records of a development machine and the client files that
pair with them, with the existing proof builders. It makes no host key: the
machine makes its own at its first boot and writes its enrolment request
(`host.public`, `enrol.nonce`, `enrol.doc`) under `/nonos/nsh`. Its keys are
its own: every run draws a key space from the OS generator and mixes it into
every builder seed, so the authority, role-table and user keys are new each
time and nobody with this source can make them. Only the proofs keep the
builders' fixed seeds. Because the keys change each run, one run writes
every file:

```
cd userland/nsh_server_proofs
cargo run --bin nsh-devkit -- <records dir> <client dir>
cargo run --bin nsh-devkit -- enrol <records dir> <client dir> \
    host.public enrol.doc LOADER_HEX
```

An optional last argument is the clock in milliseconds since the epoch; the
default is the wall clock. The code is `src/kit/devkit` in
`nsh_server_proofs`; `tests/devkit_fresh.rs` proves the keys are fresh and
that the records and the client files pair.

The records of the machine, named as `/nonos/nsh` holds them:

- `roles`, `roles.anchor`: `TableB::default()` issued an hour before the
  clock, trusting a revocation list for `MAX_REVOCATION_AGE_MS` (one day,
  the most the format allows); the anchor is the 32 raw bytes.
- `revocations`: `RevB::default()` issued an hour before the clock.
- `enrol`, with `enrol`: the certificate of the proof spec (`Spec::cert`) naming
  the machine read from `enrol.doc` (its AK, PCRs 0, 1, 2 and 7 and its
  other PCR 4 applications) and the host keys in `host.public`, with
  `not_after_ms` 30 days after the clock, signed by `AUTHORITY`. The fleet
  id is `[0xF1; 16]`, the host name `db-1.eu.example`.

The client files, named as `nsh` takes them:

- `user.secret` (`--key`): the `nsh_roles_proofs` `User` key in nsh-enrol
  secret-file format (`NSHA\x01\x00\x00\x00`, ed seed, ml public, ml secret).
- `authority.public` (`--authority`): the `AUTHORITY` hybrid public key,
  Ed25519 (32 B) then ML-DSA-65 (1952 B).
- `grant` (`--grant`): `GrantB::default()`, `operator` for the `User`,
  from an hour before the clock for 7 days.
- `--fleet f1f1f1f1f1f1f1f1f1f1f1f1f1f1f1f1`, `--host db-1.eu.example`.

Every window opens an hour before the clock so a guest a little behind the
machine that made the files still falls inside. The revocation list is the
short one: put a fresh one on the machine within a day; the image itself
never ages, since it carries no list.

The proofs (`nsh_server_proofs`, `devkit` and `devkit_cli`) open the records
exactly as `nsh.front` does (the enrolment whole, `RoleStore::new`) with host
keys that belong to the machine, serve them on loopback at the wall clock, and run
the real `nsh` command line against them with the client files: it logs in,
runs a command and exits 0. The same records served a day later are refused.

## The development twin

`tools/nonos-dev-image --nsh` (or `--profile server`) builds a development
twin with both capsules, in the throwaway copy under `target/dev/tree`,
sealed with the scratch keys of CI; with `--nsh` it also runs the devkit, writing
the records to `target/dev/nsh-records` and the client files to
`target/dev/nsh-client`, outside the copy. Nothing is baked into the image.
Boot it with a vTPM (nsh-server-runbook.md, section 6).

## Running the boot test

Inside the booted guest, `nsh.attest` and `nsh.front` come up in the network
spawn plan (attest first). `nsh.front` opens `0.0.0.0:2222`. From a machine that
can reach the guest, with the client files generated above:

```
nsh --connect <guest-ip>:2222 --host db-1.eu.example \
    --fleet f1f1f1f1f1f1f1f1f1f1f1f1f1f1f1f1 \
    --authority authority.pub --releases releases.txt \
    --key user.nshakey --grant grant.bin
```

The client checks the hybrid signature of the host, its enrolment, and its
attestation **before** sending the user credential, then logs in and runs a
command (`echo nsh-$((6*7))` → `nsh-42`), exactly as the loopback proof does.

## What remains, the exact boundaries

1. **A development twin is refused at PCR 14.** Its capsules are admitted
   on their Merkle path alone, and the client refuses them before any
   credential is sent (nsh-vps-runbook.md, step 3a). The capsules of a sealed server
   image are vendor-admitted.
2. **The client `--releases` file must match the live guest.** The client
   checks the live document against `--releases`, whose line
   `release VERSION PCR8 PCR9 LOADER FRONT NETWORK,...` carries the measurements
   of the booted guest; `nsh-probe` writes it from the live guest.
3. **The seal writes the trust sets.** It writes the trust artifacts in
   `nonos-data/trust/capsules/` (`nsh_front.*`, `nsh_attest.*`) with the
   release keys (nsh-server-runbook.md, section 2).
4. **First in-guest listener.** On the booted development guests recorded
   in `nsh-vps-runbook.md` (What has been run), net.sockets passed
   the OP_LISTEN of nsh.front on to the `net.tcp` service, which in every
   desktop profile is the one of net.core, and net.core then refused LISTEN and ACCEPT as
   unknown operations, so a connection to 2222 was reset. net.core now has
   a passive open that takes listens from net.sockets alone and only on the
   Direct route (`capsule_net_core/src/listeners/`). On a guest built with the answers of nsh.attest carrying their header,
   nsh.front listens on 2222 once Direct is chosen, nsh-probe
   reads the live document, and `nsh` runs its checks up to PCR 14, where
   it refuses the path-only capsules of the development image before any
   credential is sent (nsh-vps-runbook.md, step 3a).
