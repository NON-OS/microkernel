# nsh.front / nsh.attest: development records and the boot test

The development records, the development twin, the boot test and the boundaries of the in-guest nsh/1 host described in [the nsh.front page](nsh-front-devkit.md).

## Development records (the devkit)

The devkit makes the records of a development machine and the client files that
pair with them, with the existing proof builders. It makes no host key: the
machine makes its own at its first boot and writes its enrolment request
(`host.public`, `enrol.nonce`, `enrol.doc`) under `/nonos/nsh`
([`userland/capsule_nsh_attest/src/request.rs:34`](../../userland/capsule_nsh_attest/src/request.rs#L34 "PUBLIC_PATH")). Its keys are
its own: every run draws a key space from the OS generator and mixes it into
every builder seed, so the authority, role-table and user keys are new each
time and nobody with this source can make them. Only the proofs keep the
fixed seeds of the builders ([`userland/nsh_server_proofs/src/kit/devkit/fresh.rs:29`](../../userland/nsh_server_proofs/src/kit/devkit/fresh.rs#L29 "fresh")). Because the keys change each run, one run writes
every file ([`userland/nsh_server_proofs/src/bin/nsh_devkit.rs:39`](../../userland/nsh_server_proofs/src/bin/nsh_devkit.rs#L39 "USAGE")):

```
cd userland/nsh_server_proofs
cargo run --bin nsh-devkit -- <records dir> <client dir>
cargo run --bin nsh-devkit -- enrol <records dir> <client dir> \
    host.public enrol.doc LOADER_HEX
```

An optional last argument is the clock in milliseconds since the epoch; the
default is the wall clock. The code is [`userland/nsh_server_proofs/src/kit/devkit/mod.rs:27`](../../userland/nsh_server_proofs/src/kit/devkit/mod.rs#L27 "files");
[devkit_fresh.rs](../../userland/nsh_server_proofs/tests/devkit_fresh.rs#L49 "the_devkits_keys_are_fresh_and_pair_with_each_other") proves the keys are fresh and
that the records and the client files pair.

The records of the machine, named as `/nonos/nsh` holds them
([`userland/nsh_server_proofs/src/kit/devkit/files.rs:49`](../../userland/nsh_server_proofs/src/kit/devkit/files.rs#L49 "records")):

- `roles`, `roles.anchor`: `TableB::default()` issued an hour before the
  clock, trusting a revocation list for `MAX_REVOCATION_AGE_MS` (one day,
  the most the format allows; [`userland/nsh_roles/src/policy/mod.rs:43`](../../userland/nsh_roles/src/policy/mod.rs#L43 "MAX_REVOCATION_AGE_MS")); the anchor is the 32 raw bytes
  ([`userland/nsh_server_proofs/src/kit/devkit/make.rs:30`](../../userland/nsh_server_proofs/src/kit/devkit/make.rs#L30 "table")).
- `revocations`: `RevB::default()` issued an hour before the clock
  ([`userland/nsh_server_proofs/src/kit/devkit/make.rs:34`](../../userland/nsh_server_proofs/src/kit/devkit/make.rs#L34 "revocations")).
- `enrol`, with `enrol`: the certificate of the proof spec (`Spec::cert`) naming
  the machine read from `enrol.doc` (its AK, PCRs 0, 1, 2 and 7 and its
  other PCR 4 applications) and the host keys in `host.public`, with
  `not_after_ms` 30 days after the clock, signed by `AUTHORITY`
  ([`userland/nsh_server_proofs/src/kit/devkit/make.rs:45`](../../userland/nsh_server_proofs/src/kit/devkit/make.rs#L45 "enrol_for"), [`userland/nsh_server_proofs/src/kit/devkit/window.rs:29`](../../userland/nsh_server_proofs/src/kit/devkit/window.rs#L29 "ENROL_MS")). The fleet
  id is `[0xF1; 16]`, the host name `db-1.eu.example`
  ([`userland/nsh_attest_proofs/src/build/spec_default.rs:33`](../../userland/nsh_attest_proofs/src/build/spec_default.rs#L33 "host")).

The client files, named as `nsh` takes them ([`userland/nsh_server_proofs/src/kit/devkit/files.rs:68`](../../userland/nsh_server_proofs/src/kit/devkit/files.rs#L68 "client")):

- `user.secret` (`--key`): the `nsh_roles_proofs` `User` key in nsh-enrol
  secret-file format (`NSHA\x01\x00\x00\x00`, ed seed, ml public, ml secret;
  [`userland/nsh_server_proofs/src/kit/devkit/files.rs:31`](../../userland/nsh_server_proofs/src/kit/devkit/files.rs#L31 "KEY_FILE")).
- `authority.public` (`--authority`): the `AUTHORITY` hybrid public key,
  Ed25519 (32 B) then ML-DSA-65 (1952 B).
- `grant` (`--grant`): `GrantB::default()`, `operator` for the `User`,
  from an hour before the clock for 7 days ([`userland/nsh_server_proofs/src/kit/devkit/window.rs:27`](../../userland/nsh_server_proofs/src/kit/devkit/window.rs#L27 "GRANT_MS")).
- `--fleet f1f1f1f1f1f1f1f1f1f1f1f1f1f1f1f1`, `--host db-1.eu.example`.

Every window opens an hour before the clock so a guest a little behind the
machine that made the files still falls inside ([`userland/nsh_server_proofs/src/kit/devkit/window.rs:25`](../../userland/nsh_server_proofs/src/kit/devkit/window.rs#L25 "EARLY_MS")). The revocation list is the
short one: put a fresh one on the machine within a day; the image itself
never ages, since it carries no list.

The proofs ([devkit](../../userland/nsh_server_proofs/src/tests/devkit.rs#L34 "devkit_machine_records_are_the_ones_nsh_attest_reads_and_hold_no_secret") and
[devkit_cli](../../userland/nsh_server_proofs/src/tests/devkit_cli.rs#L69 "nsh_logs_in_to_the_devkit_host_at_the_wall_clock")) open the records
exactly as `nsh.front` does (the enrolment whole, `RoleStore::new`) with host
keys that belong to the machine, serve them on loopback at the wall clock, and run
the real `nsh` command line against them with the client files: it logs in,
runs a command and exits 0. The same records served a day later are refused
([`userland/nsh_server_proofs/src/tests/devkit_cli.rs:77`](../../userland/nsh_server_proofs/src/tests/devkit_cli.rs#L77 "nsh_is_refused_by_devkit_fixtures_a_day_old")).

## The development twin

`tools/nonos-dev-image --nsh` (or `--profile server`) builds a development
twin with both capsules ([`tools/nonos_dev_image/devkit.py:29`](../../tools/nonos_dev_image/devkit.py#L29 "NSH_FEATURES")), in the throwaway copy under `target/dev/tree`
([`tools/nonos_dev_image/paths.py:28`](../../tools/nonos_dev_image/paths.py#L28 "TREE")),
sealed with the scratch keys of CI ([`tools/nonos_dev_image/trust.py:34`](../../tools/nonos_dev_image/trust.py#L34 "scratch")); with `--nsh` it also runs the devkit, writing
the records to `target/dev/nsh-records` and the client files to
`target/dev/nsh-client`, outside the copy ([`tools/nonos_dev_image/devkit.py:30`](../../tools/nonos_dev_image/devkit.py#L30 "NSH_RECORDS")). Nothing is baked into the image.
Boot it with a vTPM (nsh-server-runbook.md, section 6).

## Running the boot test

Inside the booted guest, `nsh.attest` and `nsh.front` come up in the network
spawn plan (attest first, [`src/userspace/init/spawn_plan/network/spawn.rs:35`](../../src/userspace/init/spawn_plan/network/spawn.rs#L35 "spawn_nsh_attest")). `nsh.front` opens `0.0.0.0:2222`. From a machine that
can reach the guest, with the client files generated above:

```
nsh --connect <guest-ip>:2222 --host db-1.eu.example \
    --fleet f1f1f1f1f1f1f1f1f1f1f1f1f1f1f1f1 \
    --authority authority.public --releases releases.txt --files-sha256 PIN_HEX \
    --key user.secret --grant grant
```

`--files-sha256` pins the trust files ([`userland/nsh_client/src/connect/files.rs:94`](../../userland/nsh_client/src/connect/files.rs#L94 "pinned")) as
[the log-in runbook](nsh-vps-runbook-enrol-and-log-in.md) describes.

The client checks the hybrid signature of the host, its enrolment, and its
attestation **before** sending the user credential, then logs in and runs a
command (`echo nsh-$((6*7))` → `nsh-42`), exactly as the loopback proof does.

## What remains, the exact boundaries

1. **A development twin is refused at PCR 14.** Its capsules are admitted
   on their Merkle path alone, and the client refuses them before any
   credential is sent (nsh-vps-runbook-probe.md, step 3a). The capsules of a sealed server
   image are vendor-admitted.
2. **The client `--releases` file must match the live guest.** The client
   checks the live document against `--releases`, whose line
   `release VERSION PCR8 PCR9 LOADER FRONT NETWORK,...`
   ([`userland/nsh_client/src/connect/releases.rs:40`](../../userland/nsh_client/src/connect/releases.rs#L40 "release")) carries the measurements
   of the booted guest; `nsh-probe` writes it from the live guest.
3. **The seal writes the trust sets.** It writes the trust artifacts in
   `nonos-data/trust/capsules/` (`nsh_front.*`, `nsh_attest.*`) with the
   release keys (nsh-server-runbook.md, section 2).
4. **First in-guest listener.** On the booted development guests recorded
   in `nsh-vps-runbook-runs.md`, net.sockets passed
   the OP_LISTEN of nsh.front on to the `net.tcp` service, which in every
   desktop profile is the one of net.core, and net.core then refused LISTEN and ACCEPT as
   unknown operations, so a connection to 2222 was reset. net.core now has
   a passive open that takes listens from net.sockets alone and only on the
   Direct route ([`userland/capsule_net_core/src/listeners/gate.rs:27`](../../userland/capsule_net_core/src/listeners/gate.rs#L27 "listen_allowed")). On a guest built with the answers of nsh.attest carrying their header,
   nsh.front listens on 2222 once Direct is chosen, nsh-probe
   reads the live document, and `nsh` runs its checks up to PCR 14, where
   it refuses the path-only capsules of the development image before any
   credential is sent (nsh-vps-runbook-probe.md, step 3a).
