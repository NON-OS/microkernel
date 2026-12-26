# ADR 0024, start clients: how a program of a bundle starts another

Part of the [start](0024-toolchains-in-a-verified-region-start.md)
amendment of ADR 0024, record G2, with the row names of G3 and the Go cap
of G6. Proposed; not built. It closes two gaps of the
[chain](0024-toolchains-in-a-verified-region-start-chain.md) page: a run
cannot read the signed files of the program it would start, and a child
rooted below its starter cannot read what its starter made.

## The gaps

- **The signed files.** A chain start is made "the same way" as a root
  start, from `/capsules/tc-Q.nonos_id_cert.bin`, `.manifest.bin` and
  `.zk_trailer.bin`. A run reaches its root and `/toolchains/<own>` alone
  ([`userland/capsule_vfs/src/server/fs_gate/caller_root.rs:79`](../userland/capsule_vfs/src/server/fs_gate/caller_root.rs#L79 "CallerRoot::Rooted(root)")),
  so each read is EACCES and no chain start can be made.
- **The child root.** A child rooted at `<root>/child/<word>` reaches
  neither the objects clang wrote for ld.lld nor the package files the go
  tool hands compile; only its starter could lay them, and no client knows
  which files a program will open.
- **The clients.** clang starts ld.lld through musl `posix_spawn`
  ([`spawn.c:6`](../userland/nonos_musl/overlay/src/nonos/spawn.c#L6 "posix_spawn")),
  cargo starts rustc through the `Command` of nonos-std
  (`toolchain/nonos-std/sys/process/nonos/spawn.rs`), and the go tool
  starts compile, asm and link through its own syscall package (patch
  0024 of `userland/nonos_go/patches`). None calls the libc of the
  Terminal that the units page names.

## Decision

1. **The signed files of the own bundle.** The rooted rule of S5
   (`own_toolchain.rs`) answers once more: a rooted caller whose tree has
   bundle B may `OP_STAT`, and `OP_OPEN` for read alone, exactly
   `/capsules/tc-Q.nonos_id_cert.bin`, `/capsules/tc-Q.manifest.bin` and
   `/capsules/tc-Q.zk_trailer.bin`, for each Q whose tree `/tmp/tc/Q` has
   bundle B in `TREE_BUNDLES`. No list of `/capsules`, no other name, no
   write flag. The files are public parts of the trust set; reading them
   gives a run nothing it can start without the kernel checks: the row
   hash, the bundle of the chain, the verified spawn.
2. **The child shares the root.** A chain child is rooted at the root of
   its starter, not below it, so `cc`, clang and ld.lld, or the go tool and
   compile, see one tree of files as on any system. The row `distinct` of
   the chain rule gives way to `reclaim`, and `root` carries the directory
   below. What keeps a chain bounded stays: the bundle, depth below 2, at
   most 4 live runs, the spent cell, the root reservation, the child pairs.
   A child holds no cap past its starter (`strict_missing`) and no path
   past its root, so it can do nothing its starter could not; the most a
   hostile compiler gains is to spoil the outputs of a sibling, which its
   own output reaches in the link anyway. A link one run makes in the root
   leads another nowhere past it: the walk asks the gates again of the
   path each link leads to
   ([`link_walk.rs:19`](../userland/capsule_vfs/src/server/link_walk.rs#L19 "rebuilt over the paths")),
   and every run of the chain is held to that one root. Condition R3 of
   the first review asked for distinct child roots under `child/`; a
   shared root makes no
   child root to nest or collide. The one root a tree reclaims is a run
   name of that tree, and a root start of row Q waits, EAGAIN at step 13,
   while any process rooted at or below `/tmp/tc/Q`, by whole components,
   is left in the process table, so no reclaim takes a root a child of an
   earlier chain still holds. A child it starts in the meantime is rooted
   in the same tree and holds the start back too; the depth bound stops
   the chain, `add_under` takes no child of an `ends_with` that is gone,
   and teardown ends each level, which leaves the table as an orphan
   ([`tool_children.rs:60`](../src/process/exit/tool_children.rs#L60 "flag_orphan")).
   The refusal takes no reservation slot.
3. **The directory of the child.** On a chain start the field `root`
   carries the working directory of the child: an absolute path that
   normalizes at or below the root of the caller, at most 255 bytes, else
   EINVAL at step 4. The kernel writes it as `cwd=`. Empty is the root.
4. **The row of a path.** A client maps the path it would start, below
   `/toolchains/B/`, to a row by its last component: `.elf` dropped, each
   `.` made `-`. `bin/ld.lld` is row `ld-lld`, `pkg/tool/nonos_amd64/compile.elf`
   is row `compile`. A name off the rule of the table is EINVAL before any
   read. The client then reads the three files of the row, and returns
   the errno of the first refusal unchanged: EACCES from the gate for a
   row of no tree of its bundle, absent or of another bundle alike, ENOENT
   for a file of a row of its bundle that is not there, then the errno of
   the call. The seal (S2) refuses a bundle in which two files map to one
   row and a row name twice across bundles; two rows may name one file.
   `row_name` lives in `nonos_toolchain_bundle` beside `parse_starts` (S1),
   so the seal and every client map alike. clang starts ld.lld by the
   path `--ld-path` hands it, which its starter gives as
   `/toolchains/llvm/bin/ld.lld`; a path not below `/toolchains/`, a store
   path among them, takes no chain start and meets the ProcessSpawn check.
5. **The clients.** Each starts a path below `/toolchains/` from a rooted
   process with `MkToolchainStart`, never `MkProcSpawn`, and never tries
   the other call after a refusal. The path test comes first, before the
   ProcessSpawn check that refuses a bundle program today
   ([`spawn.c:267`](../userland/nonos_musl/overlay/src/nonos/spawn.c#L267 "CAP_PROCESS_SPAWN"),
   `holds_spawn` in nonos-std `spawn.rs`), and the retry without stdio
   routes that `spawn.c` makes on EINVAL never applies to a chain start:
   - musl `posix_spawn` and `posix_spawnp`, in a new `spawn_chain.c`;
   - the `Command` of nonos-std, in a new `chain.rs` beside `spawn.rs`;
   - the syscall package of Go, in a patch after 0026: a path of the tool
     directory of a GOROOT below `/toolchains/` takes this call in place
     of the named form.
   Each passes the arguments and the variables its caller gave, maps its
   stdio to the six route bits as for `MkProcSpawn`, and retries EAGAIN
   from 20 ms, doubling to 1 s, up to `ROOT_RETRY_S`. The counter of patch
   0024 drops when the go tool has waited for a child, never at its exit;
   at 4, the fifth start blocks until it drops, at most `ROOT_RETRY_S`,
   then EAGAIN; it reaps nothing itself. S9 lands the three clients.
6. **The rust bundle.** It carries no program today
   (`tools/nonos_toolchain_trees/rust.py`). The client of nonos-std is
   built and tested, and a chain of cargo, rustc and its linker waits on a
   rust bundle that carries all three, since a chain never crosses a
   bundle. rustc must start the linker itself, `-C linker` naming it:
   the `gcc-ld` wrapper that starts `rust-lld` would be a fourth run deep,
   past the depth bound.

## Why not the alternatives

- **The kernel takes the signed files by row.** It would bake three
  files for each of 64 rows into every kernel, and the route would read
  its pieces two ways. The rule above opens public files read only.
- **Keep the child below its starter.** The starter would have to copy
  every input of every child in and every output out, knowing what each
  program opens; no client can.

## Tests and planted reverts

| Unit | Test | What it proves | Planted revert it catches |
|---|---|---|---|
| S1 | `nonos_toolchain_bundle/tests/row_name.rs` | `ld.lld`, `compile.elf`, `cpython` map as above; a name off the rule, a path outside `/toolchains/B/` refused; two files of one row refused | `.` kept in the name |
| S1 | `nonos_toolchain_bundle/tests/row_name.rs`, more | `row_name` refuses `.elf` alone and an empty last component | a path taken whole |
| S5 | `fs_proofs/src/vfs_own_toolchain_tests.rs`, more | a run of bundle B stats and opens for read the three files of a row of B; EACCES for a row of another bundle, a fourth name, a list of `/capsules`, a write flag | the bundle of the row not compared |
| S9 | `nonos_musl/test/fake/spawn_chain_tests.c`, reverts in `reverts_spawn.py` | musl takes a path below `/toolchains/` before the ProcessSpawn check and any other path after it, maps it to its row, reads its files, returns EINVAL, EACCES and ENOENT as above, retries EAGAIN with backoff, and asks no `MkProcSpawn` and no start without routes | a fallback to `MkProcSpawn` on EPERM |
| S9 | `std_pal_proofs/src/sys/process/chain_tests.rs` | the same for the `Command` of nonos-std | a fallback to `MkProcSpawn` on EPERM |
| S9 | `tools/nonos_go_probe`, more | a fifth compile waits until the go tool has waited for a child, and gives EAGAIN after `ROOT_RETRY_S`; a refused start is not asked again in another form | the cap of 4 dropped |
| S7 | `kernel_proofs/src/syscall/microkernel/toolchain_start_tests.rs`, more | a root start of row Q while a process rooted in `/tmp/tc/Q` is left is EAGAIN, and goes once it is reaped; a process rooted in `/tmp/tc/Qx` holds back no start of Q | the wait for the processes of the tree dropped |
