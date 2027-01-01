# nonos-install-mac: overview

This page is for anyone who needs to know what the Apple silicon installer
is and where it sits, before reading how it works
([design.md](design.md)) or using it
([../install-a1-dev.md](../install-a1-dev.md)).

## What it is

`nonos-install-mac` is a command-line program run with `sudo` in the macOS
a Mac already has. It prepares a second macOS installation, `NONOS`, in
its own APFS volume group, places the first stage of NØNOS (`boot.bin`) on that
installation data volume after checking it, and writes the script that
registers the stage as the boot object of that installation from recoveryOS.
It also removes all of it again. The installation of macOS itself stays
the default and is never named by a command that changes anything
([`nonos_group`](../../../tools/nonos-install-mac/src/guard.rs#L101 "nonos_group"), [`plan_remove`](../../../tools/nonos-install-mac/src/guard.rs#L130 "plan_remove")).

The Apple boot policy is per installation: lowering it, and registering a
custom boot object, are done in the recoveryOS of that installation, entered
as one true recoveryOS (1TR), with the password of an administrator
(`bputil`, `kmutil configure-boot`). The installer cannot do those steps
from macOS. It writes them as a script, and the person runs it there.

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    person[Person, sudo] -->|commands| inst[nonos-install-mac]
    inst -->|diskutil, tmutil| macos[macOS container]
    inst -->|boot.bin, recovery.sh| data[NONOS - Data]
    inst -->|two copies| record[Install record]
    rec[recoveryOS 1TR] -->|runs| script[recovery.sh]
    script -->|bputil, kmutil| policy[NONOS boot policy]
    policy -->|iBoot enters| stage[boot.bin]
```

## Commands

| Command | What it does |
|---|---|
| `prepare` | Adds the `NONOS` APFS volume to the macOS container and records it ([`flow_prepare.rs:14`](../../../tools/nonos-install-mac/src/flow_prepare.rs#L14 "prepare")) |
| `verify` | Checks a release `boot.bin` against its SHA-256 and both signatures; writes nothing ([`verify.rs:80`](../../../tools/nonos-install-mac/src/verify.rs#L80 "check")) |
| `stage` | Verifies, then writes `boot.bin`, `recovery.sh` and a record copy to `NONOS - Data` ([`flow_stage.rs:158`](../../../tools/nonos-install-mac/src/flow_stage.rs#L158 "install")) |
| `uninstall` | Removes exactly what the record names ([`flow_uninstall.rs:15`](../../../tools/nonos-install-mac/src/flow_uninstall.rs#L15 "uninstall")) |
| `partition` | Adds raw GPT partitions beside the macOS container; only in a build with the `partition` feature, which needs a sign-off flag to build (see [design.md](design.md)) |

## Builds

- **Release**: checks `boot.bin` against the release keys compiled in
  ([`build.rs:44`](../../../tools/nonos-install-mac/build.rs#L44 "ed")); a build without them stops.
- **Development** (`--features dev-trust`): also accepts `--dev-trust
  <dir>`, scratch keys from a directory, and prints a red banner on every
  run ([`BANNER`](../../../tools/nonos-install-mac/src/dev_trust.rs#L11 "BANNER")).
- **Partition** (`--features partition`): adds `partition` and the
  partition half of `uninstall`. A build of it, debug or release, stops at
  compile time unless `RUSTFLAGS="--cfg release_partition_reviewed"` is
  given ([`main.rs:59`](../../../tools/nonos-install-mac/src/main.rs#L59 "release_partition_reviewed")). A build without the feature carries no code that
  resizes a container or erases a partition.

## Where it sits

The installer is step 0 of the Apple silicon boot chain in
[the roadmap](../../roadmap/apple.md): it puts the first stage
(`nonos-apple-stage1`) where iBoot enters it. The stage then reads the
machine and admits a kernel ([../rollback.md](../rollback.md) for its
rollback floor).
