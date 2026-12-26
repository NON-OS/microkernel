# usercopy_proofs

Host tests for the kernel's copies between its own buffers and user memory,
`src/usercopy`, mounted whole by `#[path]` ([`userland/usercopy_proofs/src/lib.rs:251`](src/lib.rs#L251 "src/usercopy/mod.rs")):
the range policy, the four-level walk with its access and memory checks, the
page by page transfer through the directmap, and the typed and heap readers
over it.

The paging, the directmap, the memory map and SMP are replaced by
`src/model.rs`. Every page table and frame is an aligned host allocation named
by its host address, so the directmap of the model starts at zero
([`memory.rs:36`](src/memory.rs#L36 "DIRECTMAP_BASE")). The model builds its tables with its own index
arithmetic and the descriptor constructors of the kernel tree, never with the
walk under test. It keeps the frames made as memory for `covers_ram`
([`model.rs:43`](src/model.rs#L43 "pub fn covers_ram")), and its serve point
([`model.rs:48`](src/model.rs#L48 "pub fn serve")) runs a hook a test sets: another CPU's unmap,
landing where a copy answers TLB shootdowns.

The properties live in `src/check.rs` and draw every choice from bytes, so
the tests and the fuzz targets of [`fuzz/`](fuzz/README.md) ask the same questions:

- `paths` ([`check.rs:179`](src/check.rs#L179 "pub fn paths")): a window of user pages, each absent,
  readable, writable, the kernel's alone or a device window, at an ordinary
  address, at the top of user space or at page zero, and ranges near it, in
  the kernel half or wrapping. Every path (validate, copy in and out, the
  heap and typed readers) answers as an independent reading of the policy
  and the page states does ([`check.rs:84`](src/check.rs#L84 "pub fn expected")); an
  accepted copy moves exactly its range, and a refused one moves no byte
  either way.
- `unmapped` ([`check.rs:267`](src/check.rs#L267 "pub fn unmapped")): one page of a run is
  taken out at a serve point of a copy under way, half the time the page a
  copy is on when it first stops to serve ([`check.rs:287`](src/check.rs#L287 "first_stop")).
  No byte reaches the frame after it left
  ([`check.rs:325`](src/check.rs#L325 "a byte reached a frame")), a refused copy has moved a
  prefix and nothing else, and a reader answers with every byte or none.
- `data_calls` ([`data.rs:33`](src/check/data.rs#L33 "pub fn data_calls")): the same windows,
  and the user object calls, MkDataFeed, the crypto calls' vector readers, the
  artifact copies of MkProcSpawn and local_image's copy and digest on ranges near
  them. Each answers as the call's words, the policy and the page states say, a
  put or a feed keeps exactly the caller's bytes, a read writes exactly what it
  answers, and a refused call moves no byte either way.
- `crypto_calls` ([`crypto.rs:426`](src/check/crypto.rs#L426 "pub fn crypto_calls")): the same
  windows, a capsule's answer drawn with them, and the crypto calls themselves:
  the seals and opens with and without AAD, the HMAC, the HKDF and both X25519
  calls, over the capsule client and a round trip that answers as drawn
  ([`lifecycle.rs`](src/services/lifecycle.rs)). Each answers as the call's
  checks, the policy, the page states and the capsule say, a call that answers
  writes exactly the capsule's bytes where it says, and a refused one writes no
  byte.

`src/tests/edges.rs` names the cases: a range that wraps, one that ends one
byte into the kernel half with its user part mapped, a gap in the middle, a
table at each level that withholds user access, each leaf by its own bits, a
2 MiB block at any offset and into the page after it, the typed readers, and
the bounds this crate states against those of the kernel.

`src/tests/race.rs` races eight threads ([`race.rs:138`](src/tests/race.rs#L138 "eight_threads_race")): four callers, each
in its own space, and four writers that flip the caller's user pages word by word
while it reads them through every reader a system call takes its arguments by,
the usercopy readers and the crypto calls' `read_array` and `read_vec` mounted from
`src/syscall/dispatch/crypto` with the kernel's `SyscallResult` (`src/syscall`). Each
answers a kernel copy, every byte one a writer stored and read once, that does not
move after the call returns; a word read as a word is one the writer stored.

`src/tests/refusals.rs` drives each buffer a system call takes fallibly to its refusal. The
test heap refuses every allocation of a thread that asks it to, and counts them
([`userland/usercopy_proofs/src/heap.rs:89`](src/heap.rs#L89 "pub fn refusing")). The payload of an IPC send
(`src/syscall/microkernel/ipc/payload_in.rs`), the bounce buffer of a data read
(`src/syscall/microkernel/data/read_bounce.rs`), the buffers of MkStoreRead
(`src/syscall/microkernel/store_read.rs`) and MkDriveRead
(`src/syscall/microkernel/drive_read.rs`), the buffers of the user object calls
(`src/syscall/microkernel/data/user_obj.rs`), the piece of MkDataFeed
(`src/syscall/microkernel/data/feed.rs`), the vector readers of the crypto calls
(`src/syscall/dispatch/crypto/{aead,primitives}/copy.rs`), the usercopy `take_buffer` and the
`Payload` of `src/ipc/nonos_channel` each answer ENOMEM and move no byte, where an
infallible allocation would end in the OOM path; a range the caller does not hold is
refused before the heap is asked. The volume behind the data read and the store
behind MkStoreRead are stand-ins that count their reads, so a refused read is seen
to read nothing; MkStoreRead refuses a call without StoreWrite, a length or sector
out of its bounds and a range the caller does not hold before either, and MkDriveRead
refuses one without the right to its role, of no drive or past the drive's last sector
the same way, over drives kept by role with their rule as it ships. The user object
calls refuse one without UserFiles or an open volume, a length past 1 MiB and a range
the caller does not hold before the heap is asked or the volume reached, over a
stand-in volume that keeps each object by its length and byte sum alone. MkDataFeed
refuses one without StreamImport, a length past 1 MiB and a range the caller does not
hold before it takes its piece, and a page taken out under it leaves the pieces before
it sealed and none after.
`src/syscall/microkernel/local_image.rs`, which gives the local sign, verify and grant
calls the BLAKE3 of an image and a copy of a short argument, is mounted with its
`digest/`: an image is digested whole across its 1 MiB chunks, a length out of bounds
asks no heap, a range the caller does not hold or loses while it is read is EFAULT and
holds nothing, a copy is refused before the heap is asked, and a caller asks only the
capability bits it holds.

`src/tests/spawn_copies.rs` mounts the copies MkProcSpawn takes of its artifacts
and the bytes it holds for them (`src/syscall/microkernel/capsule_load`), with the
bounds of a manifest, a certificate, a trailer and argv as they ship. A copy refused
by its length or its range asks no heap, one the heap refuses or a range taken out
between its pieces is refused with nothing held, a copy for a process that ended is
not kept, a teardown frees the copies its process kept, and a hold is refused past
the heap's floor or the share of its process and given back on its drop or the
teardown. A run of random copies, with the heap refusing and the process ending at
random, on one thread and on eight, leaves each heap where it started after every
copy.

```sh
cd userland/usercopy_proofs
cargo test
```
