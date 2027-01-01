# blockfs_cut_proofs

The data volume of the kernel cut by power, on the host. The shipping
BlockFS tree and cryptoblock sector layer run over a disk double that
records every write and flush. A workload is then cut at every request it
sent, and each cut is mounted and judged.

## How it works

The crate mounts `src/fs/blockfs` whole and cryptoblock file by file with
`#[path]` ([`src/fs/cryptoblock/mod.rs`](src/fs/cryptoblock/mod.rs)). Three
cryptoblock files are doubles: the device, the RAM volume and the I/O scope.
The seal, the held run, its drain and the flush are the kernel files. So
sectors and flushes reach the double in the order the kernel sends them.

- A file write ends with the index block written and flushed, a commit to
  the header ring, then the node
  ([`src/fs/blockfs/file_close.rs:27-49`](../../src/fs/blockfs/file_close.rs#L27-L49 "close_file")).
  A commit writes the next header slot and flushes
  ([`src/fs/blockfs/commit.rs:24-35`](../../src/fs/blockfs/commit.rs#L24-L35 "commit"),
  [`src/fs/cryptoblock/write.rs:24-28`](../../src/fs/cryptoblock/write.rs#L24-L28 "write")).
- The workload makes directories, makes files, replaces files whole and
  removes names. These are the calls the volume makes for its callers
  ([`src/fs/blockfs_volume/write_or_create.rs:25-45`](../../src/fs/blockfs_volume/write_or_create.rs#L25-L45 "write_or_create")).
  On a refusal for room it reclaims once and retries, as the volume does
  ([`src/fs/blockfs_volume/reclaim.rs:103-123`](../../src/fs/blockfs_volume/reclaim.rs#L103-L123 "with_room")).
  The plan is in [`src/cut/plan.rs:68-96`](src/cut/plan.rs#L68-L96 "plan").
  The volume is 512 blocks past the header ring, so every workload runs out
  of fresh blocks and writes into reclaimed ones.
- One run records the disk after format, every request, which requests each
  call sent, and the tree after each call. The live tree is read back after
  every call and must match what the call promised
  ([`src/cut/run.rs:52-92`](src/cut/run.rs#L52-L92 "run")).
- A cut keeps every request before the last flush ahead of it. Of the writes
  after that flush, each sector is kept or lost by a seed
  ([`src/disk/after_cut.rs:37-64`](src/disk/after_cut.rs#L37-L64 "after_cut")).
- The judge mounts the cut disk. The tree must be one the workload passed
  through, from the last call wholly flushed to the call in flight. The
  volume must then take a new file and still read every file it held
  ([`src/cut/judge.rs:40-51`](src/cut/judge.rs#L40-L51 "judge")).

The tests ([`src/cut/tests.rs`](src/cut/tests.rs)):

- `ten_thousand_cuts_each_mount_a_tree_the_calls_passed_through`: three
  workloads of 200 calls, cut at every request with three draws each. That
  is 11,442 cuts (count printed by the test, 2026-12-20), all judged.
- `every_call_that_returns_has_flushed_what_it_sent`: a call never returns
  with sectors held or its last request unflushed.
- `a_torn_sector_leaves_no_more_unreadable_trees_than_measured`
  (`src/cut/torn.rs`): the same cuts with one cached sector left half
  written at each. Every one still mounts from the header ring. 1,239 of
  the 11,442 then read back short of a sector (measured 2026-12-20), and
  the test holds that count as a ceiling that may only come down.
- `no_name_or_byte_written_reaches_the_disk_in_plaintext` and
  `the_disk_under_another_key_opens_nothing` (`src/cut/at_rest.rs`):
  marked names and contents, one file then removed, never appear as any
  16-byte run on the disk the volume wrote, and the disk will not mount
  under another key.

- `a_write_refused_for_room_changes_nothing_and_a_removal_makes_it`
  ([`src/cut/room_tests.rs`](src/cut/room_tests.rs#L69 "refused")): files
  fill the volume until a write is refused even after a reclaim. Recorded:
  the refused write again, which changes neither the tree nor the files, then
  a removal, a reclaim and the write once more. Each of the 42 cuts mounts a
  tree those calls passed through and then takes a new file.
- `two_writers_on_one_file_leave_it_whole_at_every_cut`
  ([`src/cut/two_tests.rs`](src/cut/two_tests.rs#L69 "two_writers")): two
  streams take the node of one file, append their own bytes in turns and
  finish, in each order. The file ends as the bytes of the writer that
  finished last, the blocks of the other come back to a reclaim, and each of
  the 39 cuts of each order mounts the file as it was or as one writer left
  it, whole.

- `a_stick_pulled_at_any_request_fails_plainly_and_mounts_again`
  ([`src/cut/pull_tests.rs`](src/cut/pull_tests.rs#L85 "pulled")): the
  disk is pulled out at each of the 38 requests of a run of six calls, as a
  USB stick is. From the pull on, every call fails as a device that is gone
  (`DeviceUnavailable`), never as anything else and never as done. Plugged
  back in, with its unflushed sectors lost, the volume mounts with every call
  that returned still there and then takes a new file.

- `a_name_holds_the_whole_import_or_is_not_there_at_every_cut`
  (`src/cut/import_tests.rs`): the end of an import, mounted from the kernel
  ([`link`](../../src/fs/blockfs_volume/import_feed/link.rs)), is cut at every
  request, for a file of 109 bytes and two longer ones. The name then holds
  every byte with its record, or is not there, and the next import of the
  name goes through. A kept home counts its records by these names.

Four orderings were broken by hand in the kernel source to check the judge.
Each made cuts fail, and each was put back: no flush in a cryptoblock write,
the node before the commit in a file close, no commit before a create links
its node, and data blocks sent before the index without the held run. The
node before the commit also fails 6 cuts of the full volume, 13 of the two
writers and 18 checks of the pulled stick; a pulled stick reported as a device
failure rather than one gone fails 134.

## Limits

- The model is a drive that writes each 512-byte sector whole and may lose
  or reorder whatever it cached since the last flush. A drive that tears a
  sector is held to the measured count above, not to a whole tree.
- BlockFS, cryptoblock and the end of an import. The key header, the disk
  plan, the feeding of an import and the capsule store are not cut here. Neither is the flush of each block
  driver, which is its own proof.
- A host run, not a boot. The booted tier (a VM killed under load) is
  separate.

## Check it yourself

```sh
cd userland/blockfs_cut_proofs
cargo +nightly-2026-01-16 test --release -- --nocapture
```
