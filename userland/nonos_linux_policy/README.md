# nonos_linux_policy

`nonos_linux_policy` is the least-privilege box of one Linux program on NONOS,
as 256 canonical bytes (`LinuxAppPolicy`, magic `NLXPOL01`). It names:
- the program, by the BLAKE3 of its ELF;
- the services capsule_linux may serve it (`mask`);
- the market listing and release it was published under;
- the system calls it may complete (`syscall_set`, one bit per bucket of the
  kernel seal).

The layout and the reasons for it are in the plan of the marketplace plan.

`decode` accepts exactly the bytes `encode` writes. It refuses:
- a wrong length, magic or version;
- a non-zero reserved byte;
- a mask bit with no meaning;
- a syscall bit past bucket 512.

A policy therefore has one encoding, so it has one `policy_hash`. That hash
is what a release signs. `app_id` binds that hash to the program; it is what
capsule_linux notes in the seal of the kernel, and what an isolation proof is
checked against.

`unlisted` is the box for a program that arrived with no policy: a terminal,
its own home, and exec. That default is a project decision. Changing it
is changing `UNLISTED_MASK`.

`market_ready` is the rule a market release is held to. The syscall set must
name exit (60) and exit_group (231), which capsule_linux serves whatever the
set says. It must leave bucket 512 clear, where the native call lands of a guest.
So an all-ones set is never market ready.

It is a `no_std` library with no capsule, service or capability word.

`dests` is the canonical destination list that `net_dests_hash` names, with
its rules in `src/dests/mod.rs`, and `allows` decides a connect against it.

## The vendor table

`vendor::TABLE` holds the programs the vendor ships, one `VendorRow` each: the
store path, the program BLAKE3 and its policy. `build.rs` generates it from
`userland/capsule_linux/policies.txt`. It hashes each named program file
from the Linux userland build (`NONOS_LINUX_USERLAND`; `/bin/<name>` is
`<name>` there) and encodes each policy with the files of this crate, mounted by
path. It is the only copy: capsule_linux binds by it now, and the market and
`nonos_proof_abi` check vendor policies against it once the branches merge.

Without a userland build the file is still parsed and the table is empty. A
program the file names that is not in the build fails the build, as does one
program given two boxes.

On a guest test image, `NONOS_LINUX_GUEST_POLICIES` names a second list:
`userland/linux_guests/GuestPolicies.mk` writes it. It gives every test
program in /bin every service and every call, each line with its `file=`.

## Tests

49 host tests in `src/tests/`:
- the offset of every field;
- every refusal;
- the bit order of the syscall set, least significant first;
- a single-bit flip anywhere in the 256 bytes either is refused or decodes to
  a policy that encodes back to the flipped bytes;
- the hashes are domain-separated;
- two pinned vectors;
- policies.txt lines, and the three qwenchat builds of the committed file, which
  are the paths chat_pick runs;
- every vendor row decodes canonically to its own program, with zero ids;
- market_ready: both exits in, bucket 512 out, all ones never;
- the one spelling of a destination list, its hash, what it allows, and `dests=`.

```sh
cargo test --locked
cargo build --locked -Zbuild-std=core,alloc --target ../../x86_64-nonos.json
```
