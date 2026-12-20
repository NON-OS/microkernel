# capsule_linux: state, privacy and what a guest can make it hold

Where the state of a guest lives, what stays private, and the bounds on what a guest can make the capsule hold; part of [capsule_linux](../README.md).

## State and privacy

- Guest paths are confined under the family root (`file/root.rs`); the shared tree is written
  by installs only, and each family has private directories cleared on exit (`start.rs`).
  They live in the store every capsule shares, so together they hold at most 16 MiB and 128
  names (`file/system/declared/sizes.rs`), ENOSPC past either (`file/system/space/quota.rs`).
- `net/offline.rs` refuses a new internet socket once a model is held, and refuses to open a
  model while an internet socket is open.
- A program read from the store is checked by `prove` in `start_guest.rs` before it runs, and
  refused if the check fails (`origin.rs`, `attest.rs`).
- Package keyrings are pinned at build time by `build.rs`.

## What a guest can make this capsule hold

Everything a guest buffers is the memory of this capsule, and a guest is code nobody here wrote,
so each table and queue it can grow has a ceiling, refused with the errno Linux uses there:

- Tasks: 512 processes, threads and unwaited children per family, EAGAIN from fork and clone
  past it, reported as RLIMIT_NPROC (`call/spawn/tasks.rs`).
- Files being written: the family copies together stay within the private quota, ENOSPC
  past it (`file/system/space/quota.rs`); a hard link never crosses mounts (EXDEV).
- Locks: 4096 records per family, ENOLCK past it (`file/locks/lock/room.rs`).
- Datagrams: each waiting one is charged its payload and the 576 bytes against of an sk_buff
  SO_RCVBUF, as Linux charges it (`net/sock/gram_room.rs`).
- The display connection: past 1 MiB of unread events the server stops serving the client
  requests, and past 1 MiB of waiting requests a write is EAGAIN (`unix/conn.rs`); a
  committed frame is at most 16 MiB and is asked of the heap, not demanded
  (`wayland/frame_len.rs`).

These bound each structure; together they still exceed the 64 MiB heap a run gets, so a guest
that fills many of them at once can end its own family.
