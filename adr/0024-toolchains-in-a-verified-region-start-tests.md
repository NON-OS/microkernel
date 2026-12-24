# ADR 0024, start tests: each test and the planted revert it catches

Part of the [start](0024-toolchains-in-a-verified-region-start.md) amendment of ADR 0024. Accepted with conditions after its security review, each met on these pages; not built.
The units are on the [units](0024-toolchains-in-a-verified-region-start-units.md) page; the tests of the chain are at the end of this page, its rule on the [chain](0024-toolchains-in-a-verified-region-start-chain.md) page. The test tables of the [clients](0024-toolchains-in-a-verified-region-start-clients.md), [work](0024-toolchains-in-a-verified-region-start-work.md) and [paths](0024-toolchains-in-a-verified-region-start-paths.md) records are part of this page, and Done counts it.

A planted revert is a change to the code under test that the test must
fail on. Each is planted once before its unit lands, by hand or by the
mutant lane, and the failing run is recorded with the unit.

| Unit | Test | What it proves | Planted revert it catches |
|---|---|---|---|
| S1 | `nonos_toolchain_bundle/tests/starts.rs` | round trip; each refusal of the table page; a header with no rows holds no row; a file shorter than the header is refused | the strictly rising check dropped |
| S1 | `nonos_toolchain_bundle/fuzz`, target `starts` | no input panics the parser | a slice taken without `get` |
| S2 | `test_toolchain_starts.py` in `tools/nonos_dev_image_tests/` | a development seal writes a row a program, its range the file of the bundle, its hash the manifest it signed; a program that differs from its file, or a manifest past the ceiling, writes no table | the hash taken of the certificate |
| S2 | same file | a program whose PT_LOAD segments span past 65 536 pages, its file under 256 MiB, writes no table | the span taken from the file length |
| S2 | `nonos-harden/src/tests/ledger_tests.rs`, extended | a set holding the file with a ledger that lacks it fails `tree.ledger` | `toolchain_starts.bin` skipped by the walk of the ledger |
| S3 | `baked_trust_proofs/src/starts_tests.rs` | the build refuses a row with no record, a range past the body, a service with no tree or another bundle, a hash that is not of `capsules/tc-P.manifest.bin`, a manifest past the ceiling, a name or namespace of an embedded tool or a spawn site; no file bakes no row | the collision check dropped |
| S3 | `baked_trust_proofs/src/starts_rerun_tests.rs` | the build prints `rerun-if-changed` for the file, so an edit of it runs the checks again | the line dropped |
| S3 | `nonos-verify/src/release_tests.rs`, new | every entry of `ROOTS` is a file the tree holds, so a tree with no table file makes no row "missing" and the release passes as on main; it holds after the owner adds the table too | `ROOTS` naming the table before the tree holds it |
| S4 | `kernel_proofs/src/process/local_build/tool_tree_tests.rs`, extended | each row of a table has its tree; no tree holds another; the vfs list and its bundles equal the kernel list; the child pairs are tool names | a tree added to the kernel alone |
| S4 | same file, more | with an empty table every bundle is none, in `TOOL_TREES` and `TREE_BUNDLES` alike, and `is_tool_name` and `TOOL_TREES` answer as on main | a child pair taken for a tree with no bundle |
| S5 | `fs_proofs/src/vfs_own_toolchain_tests.rs`; the code of each refusal in `vfs_start_errno_tests.rs` | a run of a tree with bundle B stats, lists and opens for read under `/toolchains/B`, and stats `/toolchains`; EACCES for a list or open of `/toolchains`, for `/toolchains/C`, `/toolchains/Bx`, `/toolchains/B/../C`, an open with a write flag or a flags word cut short, mkdir, rename, copy | the test made on the path before it is normalized |
| S5 | same file | with every bundle none, each answer is the answer of main | the bundle of a tree read as present when none |
| S5 | `fs_proofs/src/vfs_read_only_store_tests.rs`, as it stands | a write on a handle opened read only under `/toolchains/B` is refused | `/toolchains` dropped from the read-only roots |
| S6 | `kernel_proofs/src/fs/toolchains/stage_tests.rs` | the chunks a range touches, first and last short; a mismatch refuses and copies nothing; a hit is copied, a miss never put | the end of the last chunk taken as the end of the image |
| S6 | `kernel_proofs/src/fs/toolchains/shelf_tests.rs`, extended | `Shelf::judge` puts no chunk; a failed check refuses the bundle and drops its chunks | `judge` written over `settle` |
| S6 | `kernel_proofs/src/fs/toolchains/stage_sites_tests.rs` | glue: the copy into the image is from the chunk scratch after its check; the route allocates nothing between the claim of the run and its end but the copy of the hashes, with no yield around it | the check made on the bounce |
| S6 | `kernel_proofs/src/fs/toolchains/stage_tests.rs`, more | the scratch starts at or past the page after the image; `MeasuredImage::staged` is given exactly the image pages | the scratch laid from the end of the image |
| S6 | `kernel_proofs/src/hardware/block_device/read_held_tests.rs` | for each of the ahci, virtio, nvme, wire and usb reads, the heap one read holds across its yields is at most `READ_HELD_MAX` | the USB read header sized for its data again |
| S6 | `kernel_proofs/src/fs/toolchains/list_rule_tests.rs`, extended | `list::held` answers none before the list is read and reads nothing | `held` written over `listed` |
| S7 | `kernel_proofs/src/stage_books/bundle_sequence_tests.rs` | steps 1 to 20 of the [route](0024-toolchains-in-a-verified-region-start-route.md) in order, each errno; nothing taken before step 10 answers; finish on every return | the manifest hash checked after the claim |
| S7 | same file | a service held at step 13 is EEXIST with no run claimed | the service check of step 13 dropped |
| S7 | same file | a range past the body at step 7 is EBADMSG with nothing taken | the range check dropped |
| S7 | same file | a caller torn down, or moved out of the broker class, between steps 16 and 18 is EPERM | the step 18 check dropped |
| S7 | `kernel_proofs/src/syscall/microkernel/toolchain_start_tests.rs` | no SpawnWindow or no Terminal holder is EPERM before any copy past the request; a bit past the routes is EINVAL; a planted header word is EINVAL; without the feature EPERM | the holder check dropped |
| S7 | same file | a manifest with SpawnWindow, AppInstall, ForeignExec, ProcessSpawn or Network is EPERM for a caller holding SpawnWindow | the ceiling dropped, the waiver of `missing` left |
| S7 | same file | EAGAIN at step 15 and ENOMEM at step 16 give the hashes claim back; vfs then reads the bundle | the release in `finish` dropped |
| S7 | `kernel_proofs/src/syscall/contract/cap_table_tests.rs`, extended | `MkToolchainStart` passes the table gate for a caller holding only the ceiling caps | the gate written as `MkProcSpawn` has it |
| S7 | `kernel_proofs/src/process/install_caps_tests.rs` | a member of a workbench that grants Network installs a bundle program without it | the ceiling applied before the member grants |
| S7 | `kernel_proofs/src/stage_books/bundle_cap_tests.rs` | a second start with an entry of the route `Live` or `Dying` is EAGAIN; the installer still takes three | the mark not asked under the lock |
| S7 | `kernel_proofs/src/process/exit/ends_with_tests.rs` | a Terminal that is no tool dies with a root run live: the run is listed and ended; a start made by a thread of the Terminal that is no leader names the tgid and ends with the Terminal; a starter made a zombie before `add_under` refuses the start; no path of the tie takes the lock of `RUNS` | the early return for a block that is no tool kept |
| S7 | same file | a teardown between the state check and the enqueue: the run is never queued, or queued and taken off; ESRCH when first; the `RUNS` record is written before the queue | the state lock let go before the enqueue |
| S7 | same file | `end` ends a child listed by `ends_with` whose parent link differs | `end` keeping the parent link test alone |
| S9 | `kernel_proofs/src/libc_slice/toolchain_start_tests.rs` | EAGAIN is retried after 20 ms, doubling to 1 s, and given back after `ROOT_RETRY_S`; any other errno at once | the retry dropped for a chain caller |
| S9 | `terminal_line_proofs/src/shell/toolchain_start_tests.rs` | a word off the name rule builds no path; the three files capped; the exported variables and the assignments in `env`; no header in `args`; EPERM reported | `env` built from every variable |
| S10 | `capsule_attack/src/bundle_start.rs`, booted | a small program and one past 16 MiB start by name; the line names the measurement of the bundle file; each reads `/toolchains/<own>` and is refused another | the run rooted with no tree |
| S10 | `capsule_attack/src/bundle_tamper.rs`, booted | a chunk changed on the stick is EBADMSG with no start; an older manifest is EACCES; an unrelated caller is EPERM | the row hash not compared |
| S10 | `capsule_attack/src/bundle_kill.rs`, booted | 100 kills of the Terminal thread at the hash read and 100 at stage yields, SMP: heap free bytes within 200 times `READ_HELD_MAX` of the start, the `[STAGE] idle` free count as before, and the next start of the bundle not EAGAIN | the scratch in a heap buffer |
| S10 | `capsule_attack/src/bundle_starter.rs`, booted | the Terminal killed right after the call and while in `finish`: the run ends, and the next start of `tool.P` is not EEXIST | the tie to the starter dropped |
| S10 | `capsule_attack/src/bundle_share.rs`, booted | four starts at once from four Terminals while the shell launches an app through the installer: one stages at a time, the rest EAGAIN, the launch completes | the one-entry cap dropped |

## The chain

| Unit | Test | What it proves | Planted revert it catches |
|---|---|---|---|
| S8 | `kernel_proofs/src/process/local_build/chain_rule_tests.rs` | each row of the rule, its errno and order; depth 2 starts, depth 3 is EPERM; the fifth live run is EAGAIN at step 3 and at step 18; another bundle is EPERM; no chain record or a local build is EPERM | the depth test made `<= 2` |
| S8 | same file | the child is rooted at the root of its starter with the `cwd=` it asked; a path outside that root, one that leaves it by `..`, or one past 255 bytes is EINVAL | the child rooted at the path it asked |
| S8 | same file | the slot makes a chain start EAGAIN at steps 3 and 11 while an entry of the route is `Live` or `Dying` and for 1 s after the last is freed; a dead tid or a lapsed slot does not; a lapsed tid takes it again at once | the slot timed from when it was taken |
| S8 | `kernel_proofs/src/stage_books/chain_spent_tests.rs` | `make_dying` sets `spent` in the shared cell, on the orphan and on the stale reclaim; N threads of one run, each killed mid-stage, leave one orphan, and every later chain start is EPERM | `spent` set in `orphan` alone |
| S8 | `kernel_proofs/src/stage_books/hold_tests.rs`, extended | the `ChainState` reference leaves the entry with the records and is dropped with the lock let go | the reference dropped inside the hold |
| S8 | `capsule_attack/src/bundle_reserve.rs`, booted | a root start killed while it holds the reservation: chains of another Terminal stage again at once | the slot not cleared at death |
| S8 | `kernel_proofs/src/stage_books/bundle_charge_tests.rs` | a chain start is charged to the account of the chain and the broker class, never to the run | the account read from the caller |
| S8 | `capsule_attack/src/bundle_chain.rs`, booted | a driver starts two programs of its bundle, each past 16 MiB: both start; another bundle is EPERM; a fifth live child is EAGAIN; the Terminal killed mid-chain ends every run | the chain not ended with its root |
| S8 | `capsule_attack/src/bundle_hog.rs`, booted, on a USB stick and under TCG | a hostile driver loops successful chain starts of a 200 MiB program, then kills its staging threads, while a second Terminal makes a root start: the root start completes within `ROOT_RETRY_S`, the chain is spent after its first orphan | the slot lapsing during a stage |
| S8 | `kernel_proofs/src/process/local_build/chain_rule_tests.rs`, more | while the slot holds, a root start of another tid at step 11 is EAGAIN and the tid of the slot takes the freed entry | the tid of the slot not preferred |
| S10 | `capsule_attack/src/bundle_cross.rs`, booted | a root start in Terminal B during a cargo chain in Terminal A: the build of A completes | the retry of EAGAIN dropped from libc |
| S10 | `capsule_attack/src/bundle_worst.rs`, booted, on a USB stick and under TCG | times the worst stage of 256 MiB whole: stage, verified spawn, loader map, zeroing on the drain; `ROOT_RETRY_S` is set to twice it | none: a measure |
