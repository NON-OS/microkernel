# ADR 0024, start units: what lands, in order, and the review of each

Part of the [start](0024-toolchains-in-a-verified-region-start.md)
amendment of ADR 0024. Accepted with conditions after its security review, each met on these pages; S1 and S3 to S5 built, S2 and S6 to S10 not built. Their tests
and planted reverts are on the
[tests](0024-toolchains-in-a-verified-region-start-tests.md) page.

Each unit lands alone, after a review of its diff, with its tests. The
review class says which trust path the diff touches; every unit that
touches one is reviewed as a trust path change. S2 and S6 to S10 land only
after ADR 0004 C0 has run and passed; S1 and S3 to S5 may land before it.

| Unit | What lands | Review class | Gate |
|---|---|---|---|
| S1 | `starts.rs` in `userland/nonos_toolchain_bundle/src/`: `parse_starts`, `write_starts`, the rules of the [table](0024-toolchains-in-a-verified-region-start-table.md); a fuzz target; `row_name` of the [clients](0024-toolchains-in-a-verified-region-start-clients.md) record; `parse_defaults` of the [paths](0024-toolchains-in-a-verified-region-start-paths.md) record; built: [`starts.rs:33`](../userland/nonos_toolchain_bundle/src/starts.rs#L33 "parse_starts") | trust: its parser decides what the kernel bakes | none: a library |
| S2 | the seal writes `policy/toolchain_starts.bin` after T7 signs the programs, refuses a manifest past the ceiling, two files of a bundle of one row or a row in two bundles, a defaults file off the rule of the [paths](0024-toolchains-in-a-verified-region-start-paths.md) record, which `nonos_toolchain_trees` lays, and a program whose PT_LOAD segments span past the 65 536 pages of the loader; `ROOTS` names the file only from the commit of the owner that adds the first sealed table | seals and the trust set | none: a build tool; it writes nothing while no toolchain ships |
| S3 | `build_toolchain_starts.rs`, `starts.rs` in `src/fs/toolchains/`, `tool_ceiling.rs`, the build refusals; built: [`build_toolchain_starts.rs:39`](../build_toolchain_starts.rs#L39 "declare_toolchain_starts"), [`starts.rs:39`](../src/fs/toolchains/starts.rs#L39 "starts"), [`tool_ceiling.rs:29`](../src/security/local_build/tool_ceiling.rs#L29 "TOOLCHAIN_CEILING") | trust: what the kernel bakes and the release carries | none: an empty table starts nothing |
| S4 | the field `bundle` of `ToolTree`, the child pairs in `is_tool_name`, `TREE_BUNDLES` in vfs, the seed of `/tmp/tc`, the proof that holds the lists equal; built: [`tool_trees.rs:32`](../src/security/local_build/tool_trees.rs#L32 "bundle"), [`tool_trees.rs:30`](../userland/capsule_vfs/src/store/owned/tool_trees.rs#L30 "TREE_BUNDLES") | the vfs gate and the names check | none: every bundle is none until a table row exists |
| S5 | `own_toolchain.rs`, the rule of the rooted gate; `starter_work.rs` and its sweep of the [work](0024-toolchains-in-a-verified-region-start-work.md) record; built: [`own_toolchain.rs:42`](../userland/capsule_vfs/src/server/fs_gate/own_toolchain.rs#L42 "own_toolchain"), [`starter_work.rs:39`](../userland/capsule_vfs/src/server/fs_gate/starter_work.rs#L39 "starter_served"), [`reap.rs:95`](../userland/capsule_vfs/src/store/fdtable/reap.rs#L95 "drop_work_of_ended") | the vfs gate | none: userland; inert while no tree has a bundle, which a test holds; it carries the [clients](0024-toolchains-in-a-verified-region-start-clients.md) record |
| S6 | `fetch_into`, `Shelf::judge`, `stage_from`, `list::held` in `src/fs/toolchains/`; `fetch` rewritten over `fetch_into`; the USB read header sized at 12 bytes; `READ_HELD_MAX` and its proof over the ahci, virtio, nvme, wire and usb reads | the chunk check, a T4 trust path | `stage_from` only behind `nonos-staged-load`; `fetch_into` on every build, the vfs answer unchanged |
| S7 | the call: its number, `toolchain_start/` with `BundleRoute`, the run root `<tree>/t.<T>.<word>` and its `cwd=` of the [work](0024-toolchains-in-a-verified-region-start-work.md) record, `Form::Toolchain`, the gate `can_ipc` in the cap table, the entry mark and the one-entry cap, a fifth record place, the claim given back in `finish`, `spawn_staged_start`, `ends_with` with `ended_with` in the list of teardown, the state lock held across the enqueue, `end` taking `ends_with`, the `RUNS` record before the queue, the ceiling at step 13 and as the last mask of the install, the wait of step 13 for the processes of the tree; the ADR 0004 pages it amends | spawn and the stage books | behind `nonos-staged-load`; without it EPERM at step 5 |
| S8 | the chain: `Form::ToolchainChild`, the chain record, depth, live count, the root of the starter for the child, child pairs, the root reservation timed from `route_free_at`, the retry cap of the Terminal, `ChainState` with `spent` set in `make_dying`, the charge, the chain case of `agrees` | spawn and the start rule | behind `nonos-staged-load` |
| S9 | the Terminal: `toolchain_start.rs` beside `tool_spawn.rs`, with the inputs, outputs and root word of the [work](0024-toolchains-in-a-verified-region-start-work.md) record and the defaults file of the [paths](0024-toolchains-in-a-verified-region-start-paths.md) record; `mk_toolchain_start` in libc, which retries EAGAIN with backoff up to `ROOT_RETRY_S`; the chain clients of the [clients](0024-toolchains-in-a-verified-region-start-clients.md) record: musl `spawn_chain.c`, nonos-std `chain.rs`, the Go patch | none: a client of the call | none: userland; against a kernel without the feature it reports the EPERM of step 5 |
| S10 | the booted tests, on a development image after the flip of ADR 0004 | none: tests | the flip |

## The order

S1 and S3 to S5 change no start and touch no stage book, kill or teardown path, which C0 proves, so they may land before C0; S5 is inert until a
row of S4 names a bundle, which only a table of S2 brings. S5 and S8 carry the [clients](0024-toolchains-in-a-verified-region-start-clients.md) record: the signed files of a chain start and the shared root. S2 waits on T7 and C0. S6 lands with
the vfs answer held equal by the T4 tests. S7 and S8 land behind the
feature. S9 lands after S7. S10 runs after the flip, T5 and T7.

## Done for T8

The tests of the tests page, with the test table of the [clients](0024-toolchains-in-a-verified-region-start-clients.md) record, pass on a development image, recorded with the
commit, the image sha256, KVM or TCG and the serial log sha256. A release
image starts a program this way only once the owner seals a table that
names it. Running what a person builds stays an open item of the
[start](0024-toolchains-in-a-verified-region-start.md#open-items-for-later-records)
page.
