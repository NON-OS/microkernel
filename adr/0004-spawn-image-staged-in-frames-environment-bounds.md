# ADR 0004, environment: why its bounds are what they are

Part of [the environment page](0004-spawn-image-staged-in-frames-environment.md)
of [ADR 0004](0004-spawn-image-staged-in-frames.md): the bounds of a start,
the need they were set from, what they cost in kernel memory, and what each
refuses past them.

## The need

The environment cargo gives a build script, as rustc-test starts one, is
45 variables and 1941 bytes for the ripgrep script: measured from a host
build of ripgrep 15.2.0 with the pinned lock, the guest paths put in and
the two certificate variables of the host left out, as the guest has none.
The old 2048 left it 107 bytes, and a crate with more features or `links`
metadata passes 64 variables
([`start_env_cargo.rs:81`](../userland/spawn_bound_proofs/src/tests/start_env_cargo.rs#L81 "a_crate_with_features_and_links_fits")).
16384 bytes is eight times that script and 256 variables five times its
count. Linux allows 2 MiB, but this kernel keeps the argv of every live
process in its heap, so the bound stays small.

## The blob and its words

A header full to every bound is 17472 bytes with the hwcap words; it
leaves the arguments 15296 bytes inside ARGV_BYTES_MAX 32768, and at least
1024 is held at compile time
([`start_header.rs:27`](../src/process/core/start_header.rs#L27 "assert")).
An argv holds at most
[`ARGV_WORDS_MAX`](../src/process/core/argv_bound.rs#L36 "ARGV_WORDS_MAX")
1024 words, the two hwcap words `set_argv` adds beside a header counted on
every arch; a full environment of 256 variables leaves the arguments 764
([`start_header.rs:38`](../src/process/core/start_header.rs#L38 "ARGV_WORDS_MAX")).
crt1 reads them into 1025 slots
([`crt1.c:42`](../userland/nonos_musl/overlay/crt/crt1.c#L42 "MAX_SLOTS")).

## What a process holds

The kernel keeps each word as a `String` of its own for the life of the
process. A block of the heap is the data, a header of 32 bytes
([`header.rs:21`](../src/memory/heap/types/header.rs#L21 "AllocationHeader"))
and a canary of 8
([`alloc_impl.rs:56`](../src/memory/heap/types/alloc_impl.rs#L56 "size_of")),
rounded up to a class of 64, 128, 256 bytes and on
([`bins.rs:28`](../src/memory/heap/types/bins.rs#L28 "CLASSES")); an empty
word takes no block, and each word takes 24 bytes of the table. The worst
argv for the heap is short words: a word of 1 to 24 bytes fills a 64-byte
block, of 25 to 88 a 128-byte one.

| Bounds | Worst argv | Held |
|---|---|---|
| 4096 bytes, no word bound, before | 2048 one-byte words and an empty one | about 180 KB |
| 32768 bytes, 2048 words | 1194 words of 25 bytes, 854 of one | about 257 KB |
| 32768 bytes, 1024 words, now | 96 words of 89 bytes, 928 of 25 | about 168 KB |

The install clones the words once to set them
([`copy.rs:112`](../src/kernel_core/process_spawn/capsule_spawn/runner/install/copy.rs#L112 "clone"),
[`local_finish.rs:49`](../src/kernel_core/process_spawn/capsule_spawn/runner/install/local_finish.rs#L49 "clone"),
[`admit.rs:31`](../src/kernel_core/process_spawn/capsule_spawn/runner/install/admit.rs#L31 "clone")),
so a start peaks at twice that, about 336 KB against 360 KB before, beside
the blob and 16 KB of slices while the words are split. The hold ledger
charges a call only for its blob
([`hold.rs:39`](../src/syscall/microkernel/capsule_load/hold.rs#L39 "hold")),
so the word bound is what keeps the rest below what 4096 bytes allowed. The
arguments are one artifact of a call, copied in one piece, and the record
heap of the staged loads grows to 27 525 120 bytes
([teardown](0004-spawn-image-staged-in-frames-teardown.md)).

## What refuses past them

Past the words the load answers E2BIG, as Linux does and as cargo reads
it to pass its arguments in a file. The words are counted before any is
kept ([`argv_text.rs:22`](../src/process/core/argv_text.rs#L22 "split_words"),
[`child.rs:85`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/child.rs#L85 "TooBig"),
[`args.rs:30`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/args.rs#L30 "TooBig")),
and a tool start holds its header and words to both bounds
([`run.rs:124`](../src/userspace/tool_capsules/run.rs#L124 "fits_with"),
[`start_header.rs:80`](../src/process/core/start_header.rs#L80 "fits_with")),
as do the `linux` command and `linux --box`
([`linux_terminal.rs:25`](../src/userspace/tool_capsules/linux_terminal.rs#L25 "argv_bound::fits"),
[`linux_box.rs:56`](../src/userspace/tool_capsules/linux_box.rs#L56 "argv_bound::fits"));
a tier run starts with three words of its own
([`run.rs:38`](../src/userspace/capsule_linux/terminal/run.rs#L38 "tier_words::argv")).
`set_argv` still refuses an argv past either bound with EINVAL
([`argv_bound.rs:52`](../src/process/core/argv_bound.rs#L52 "fits")), a
check no route now reaches. The clients refuse with E2BIG before they ask:
the C library past the blob, the words or the environment
([`start_blob.c:51`](../userland/nonos_musl/overlay/src/nonos/start_blob.c#L51 "fits")),
nonos-std
([`start_blob.rs:56`](../toolchain/nonos-std/sys/process/nonos/start_blob.rs#L56 "ARGV_WORDS"))
and the Terminal, for a start blob
([`start.rs:59`](../userland/nonos_dev/src/start.rs#L59 "WORDS_MAX")) and,
with `ENV_REFUSED`, for a tool start with an environment
([`start_words.rs:27`](../userland/nonos_shell/src/start_words.rs#L27 "words_fit")), each
bound held equal to the kernel by scripts/check_argv_bound.py.
