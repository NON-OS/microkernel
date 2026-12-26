# ADR 0024, start route: the call and its checks in order

Part of the [start](0024-toolchains-in-a-verified-region-start.md)
amendment of ADR 0024. Accepted with conditions after its security review, each met on these pages; not built. What a
killed caller leaves, and how a run ends with its starter, are on the
[ends](0024-toolchains-in-a-verified-region-start-ends.md) page.

## Who asks

The person types a command in the Terminal. A word that names no built-in
and no tool, and keeps the name rule of the
[table](0024-toolchains-in-a-verified-region-start-table.md), is looked up
as the store stem `tc-<word>`; any other word is not. The Terminal reads
`/capsules/tc-<word>.nonos_id_cert.bin`, `.manifest.bin` and
`.zk_trailer.bin`, each with a cap of its kernel bound plus one byte, and
refuses a file that reaches the cap. It builds the environment it gives a
tool and calls `mk_toolchain_start` of `toolchain_start.rs` in
`userland/libc/src/`. A run makes a chain start the same way
([chain](0024-toolchains-in-a-verified-region-start-chain.md)).

## The call

`MkToolchainStart(req_ptr)`, number `tag4(b"MTCS")` beside the two calls of
T4 ([`defs_last.rs:75`](../src/syscall/numbers/defs_last.rs#L75 "MkToolchainRead")),
in `src/syscall/microkernel/toolchain_start/`. Its gate in the cap table is
`caps.can_ipc()`, as for `MkToolRun`
([`mk_surface.rs:58`](../src/syscall/contract/cap_table/mk_surface.rs#L58 "can_ipc")),
so a chain run holding only the caps of the ceiling reaches the handler,
which asks the rest. `ToolchainStartRequest` holds seven pointers and seven
lengths, `name`, `cert`, `manifest`, `trailer`, `args`, `env`, `root`, then
`reserved`: bits 0 to 5 the stdio routes, the rest zero. `args` is the blob
of `MkToolRun`, `env` is `NAME=VALUE\0` words, and `root` is the word of the run root `<tree>/t.<T>.<word>` on a root
start ([work](0024-toolchains-in-a-verified-region-start-work.md)) and the working directory of the child on a chain start. No caps are
asked: they are those of the manifest, under the ceiling.

## The checks, in the order the kernel makes them

Steps 1 to 10 read no disk, do not yield and hold no heap past their
return. They may allocate and free with no yield between: the live count
of step 3 collects a list, and a refusal line is formatted. The name is
copied into an array of 24 bytes on the stack. The list of the region is
read through `list::held`, a new accessor that answers the list only when
`LISTED` already holds it and never reads, unlike `listed`
([`src/fs/toolchains/list.rs:51`](../src/fs/toolchains/list.rs#L51 "listed")).

| Step | What is checked | Refusal |
|---|---|---|
| 1 | the request is readable | EFAULT |
| 2 | a root start: no local build, and `Form::Toolchain` admitted, which refuses a rooted caller ([`start_rule.rs:83`](../src/security/local_build/start_rule.rs#L83 "admits")); a chain start: `Form::ToolchainChild`, admitted to a rooted tool with a chain record alone | EPERM |
| 3 | a root start: the leader of the caller holds SpawnWindow and the Terminal holder ([`holder_kind.rs:36`](../src/security/local_build/holder_kind.rs#L36 "starts_tools")); a chain start: the chain is not spent, no live root reservation, its depth and live count | EPERM, EAGAIN |
| 4 | `reserved`; `name` 1 to 24 bytes; `cert` and `manifest` 1 to `RECORD_MAX`, `trailer` 1 to `TRAILER_MAX`; `args` at most `ARGS_MAX`; `root` on a root start a word of 16 lowercase letters, digits or `-`; on a chain start empty or an absolute path at or below the root of the caller, at most 255 bytes | EINVAL |
| 4 | `env` at most `ENV_BYTES_MAX` | E2BIG |
| 5 | the kernel is built with `nonos-staged-load` | EPERM |
| 6 | the name keeps the rule; a row has it and a `TOOL_TREES` row its service; on a chain start, the bundle of the row is the name of the record the chain holds | EINVAL, ENOENT, EPERM |
| 7 | `list::held` answers; it places the bundle of that name; the range of the row lies in the baked body | EAGAIN, ENOENT, EBADMSG |
| 8 | the hashes of the bundle are not refused, nor read by a live thread | EBADMSG, EAGAIN |
| 9 | no entry of this route is in the books, `Live` or `Dying` ([bounds](0024-toolchains-in-a-verified-region-start-bounds.md#one-broker-entry)); a root start that finds one takes the reservation of the [chain](0024-toolchains-in-a-verified-region-start-chain.md#the-route-entry) page | EAGAIN |
| 10 | the image and the scratch fit the broker class, 256 MiB ([`stage_bounds.rs:23`](../src/syscall/microkernel/capsule_load/stage_bounds.rs#L23 "IMAGE_BYTES_MAX")), and its share | EINVAL, ENOMEM |

Then the steps of a staged load in the order of `sequence.rs`
([`sequence.rs:83`](../src/syscall/microkernel/capsule_load/staged/sequence.rs#L83 "fn steps")),
by a second `Steps`, `BundleRoute` of `route.rs`:

| Step | What is checked | Refusal |
|---|---|---|
| 11 | an entry, marked as of this route, for the account of the Terminal of the chain; step 9 asked again under the lock of the books | ENOMEM, EAGAIN |
| 12 | cert, manifest, trailer, the root word or the working directory, and the arguments behind the header the kernel writes from one parse of `env` ([`tool_run.rs:102`](../src/syscall/microkernel/tool_run.rs#L102 "start_env")), each copied in one piece, a first word in the form of a header refused ([`tool_argv.rs:40`](../src/userspace/tool_capsules/tool_argv.rs#L40 "tool_words")) | EFAULT, ENOMEM, EINVAL, E2BIG |
| 13 | BLAKE3 of the manifest equals the row; it decodes; its namespace and endpoints are those of the row | EACCES, EINVAL |
| 13 | the caps of the manifest within the ceiling and within the caller, with no waiver ([bounds](0024-toolchains-in-a-verified-region-start-bounds.md#the-caps-ceiling)) | EPERM |
| 13 | a root start: the service of the row is free, no live run holds its root, and no process rooted at or below its tree, by whole components, is left; a chain start: a child pair is free | EEXIST, EAGAIN, EBUSY |
| 13 | the hashes claimed for this thread when unread; from here every return gives the claim back | EAGAIN |
| 14 | the records moved into the entry, before the next yield | none |
| 15 | the rate and the search gate | EAGAIN |
| 16 | the promise and the run, image and scratch | ENOMEM |
| 17 | the hashes, then the image, staged from the bundle, below | EBADMSG, EIO, ENOMEM |
| 18 | the caller live, not torn down, of the same class; its chain record unchanged; the live count of step 3 asked again | EPERM, EAGAIN |
| 19 | the verified spawn ([`image_start.rs:80`](../src/kernel_core/process_spawn/capsule_spawn/runner/image_start.rs#L80 "agrees")), then the install, the ceiling as its last mask, and the tie to the starter | EACCES, EEXIST, EBUSY, EPERM, ENOEXEC, ESRCH |

Step 20, `finish`, gives the entry back, and the claim on the hashes when
the call still holds it, on every return. Before the child runs the kernel
prints `[TOOLCHAIN-START] program=P bundle=B pid=T measurement=M root=R
depth=D`.

## Where the bytes come from

The run holds the image and, past its last page, a scratch: the chunk
hashes when step 13 claimed them, one chunk of 64 KiB, and one bounce
buffer. `MeasuredImage::staged` is given the image pages alone
([`staging.rs:59`](../src/security/capsule_attest/image/staging.rs#L59 "pub fn staged")),
never the scratch. Step 17 reads the hashes into the scratch with
`fetch_into`, a form of `fetch`
([`src/fs/toolchains/fetch.rs:49`](../src/fs/toolchains/fetch.rs#L49 "fetch")) that writes
into buffers its caller owns. It checks them against the baked root there,
then allocates their copy for the shelf and settles it with no yield
between. For each chunk the image touches it then copies a cached chunk,
under the lock of the shelf with no yield, at most 64 KiB, straight into
the image; or reads the chunk into the bounce, copies it into the chunk
scratch, which no driver reaches, checks it there, and copies its part into
the image. `Shelf::judge` refuses the bundle on a failed check and puts no
chunk in the cache. Each piece is hashed as it lies in the run
([`staging.rs:42`](../src/security/capsule_attest/image/staging.rs#L42 "hash_to")),
then shootdowns are served and the CPU yields.
