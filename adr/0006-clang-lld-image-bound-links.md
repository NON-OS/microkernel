# ADR 0006, links: symbolic links inside the file root of a rooted process

Part of [ADR 0006](0006-clang-lld-image-bound.md), an amendment of the
[root](0006-clang-lld-image-bound-root.md) page and of the rooted gate of
the ADR 0024 [start table](0024-toolchains-in-a-verified-region-start-table.md#the-rule-of-the-rooted-gate).

**Status:** accepted with conditions after five rounds of a hostile
security review, the first three rejecting, the fourth and a fifth that
confirmed it accepting with conditions; each condition is met on
these pages and listed on the
[review](0006-clang-lld-image-bound-links-review.md) page. A change to a
trust path: the vfs gate, the link walk and the link store. L0 to L2 are built
([units](0006-clang-lld-image-bound-links-units.md#l0-built)); nothing
else here is.

| Page | What it holds |
|---|---|
| this page | the context, the decision, the terms |
| [place](0006-clang-lld-image-bound-links-place.md) | the root of a request, where a rooted link may stand, how its target is read, the tool trees, listings |
| [use](0006-clang-lld-image-bound-links-use.md) | the stamp and who may use a link, how a link is followed, why no window, moves |
| [bounds](0006-clang-lld-image-bound-links-bounds.md) | the link budgets, when a link goes, run end and teardown |
| [errors](0006-clang-lld-image-bound-links-errors.md) | the errno of every refusal, and what changes for an unrooted caller |
| [tests](0006-clang-lld-image-bound-links-tests.md) | each test and the planted revert it catches |
| [units](0006-clang-lld-image-bound-links-units.md) | the implementation units in order, the review class of each |
| [built-l1](0006-clang-lld-image-bound-links-built-l1.md) | the record of L1, the store, as built |
| [built-l2](0006-clang-lld-image-bound-links-built-l2.md) | the record of L2, the walk, as built |
| [built-l3](0006-clang-lld-image-bound-links-built-l3.md) | the record of L3, the gate, as built |
| [built-times](0006-clang-lld-image-bound-links-built-times.md) | the times of a link, set by utimensat with AT_SYMLINK_NOFOLLOW, as built |
| [review](0006-clang-lld-image-bound-links-review.md) | the review rounds, each finding, each condition and where it is met |

## Context

A process the kernel holds to a file root (MkFileRoot) is a rooted
process: a run of cc-test, rustc-test or go-test at `<tree>/<boot>.<n>`,
a child of such a run at `<run>/child/<k>`, or a local build. The rooted
gate lets it make only the ops it lists
([`rooted_ops.rs:26`](../userland/capsule_vfs/src/server/fs_gate/rooted_ops.rs#L26 "rooted_op")),
and `OP_SYMLINK` and `OP_READLINK` are not among them, so both are refused
EACCES ([`refuse.rs:53`](../userland/capsule_vfs/src/server/fs_gate/refuse.rs#L53 "EACCES")).
The store would refuse them anyway: a link stands only strictly below
`/tmp/` and outside the tool trees
([`links.rs:65`](../userland/capsule_vfs/src/store/fdtable/links.rs#L65 "link_place")),
and every run root lies in a tool tree
([`tool_trees.rs:26`](../userland/capsule_vfs/src/store/owned/tool_trees.rs#L26 "TOOL_TREES")).
The ABI says the same
([`services.toml:89`](../abi/services.toml#L89 "SYMLINK")).

Toolchains make links in their own build directories: cargo for some
uplifted outputs, build scripts that lay out a vendored tree, the go tool
and zig in their caches, a C build that names `libx.so` for `libx.so.1`.
Today such a step of a rooted run fails with EACCES and the run fails.

## Decision

1. **Inside the own root, below `/tmp`.** A rooted caller may make a link
   only strictly below its own root, strictly below `/tmp/`, and in no
   guarded, owned or tool tree that does not hold its root.
2. **The target names the root alone.** The target text is read, at make
   time, against the place the link stands; every step of that reading
   stays at or below the root. A target that would rise above the root at
   any step is refused, never clamped. An absolute target is a whole store
   path, as the process sees every other path; it is not read against the
   root.
3. **One root a request.** For the two link ops and every request that
   meets a link, on its way, at its end or below a path it removes, moves
   or copies, the root of the caller, sender 0 acting for a pid
   included, is asked once and used by every gate, the walk and the
   handler; a root the kernel cannot answer is refused.
4. **A stamp, and use under the same root.** Each link records the root
   its maker was held to, none for an unrooted maker. A stamped link is
   followed, read or moved only by a caller held to exactly that root; a
   caller whose root holds it may see that it is a link, never its text.
   An unstamped link is used only by its unrooted maker, as today.
5. **Followed in the server, never out of the stamp.** vfs resolves every
   link of a request itself, inside one request, reads a stamped target by
   the same strict reading, and asks the gates again of where it lands.
6. **Moves keep the rule.** A rename that moves a stamped link is checked
   again from the new place; no move makes a link name over 255 bytes.
7. **Bounded and gone with its maker.** 128 links a run, 512 for every
   rooted maker together, apart from the 1024 of the unrooted callers. A
   link goes when its maker ends, and with its directory when the runner,
   the reclaim of the next run or the boot removes it; never persisted.
8. **Hidden from listings.** A link in a hidden tree is listed only to a
   walk that starts inside it.

No op is added to a rooted caller but the two. What changes for an
unrooted caller is on the [errors](0006-clang-lld-image-bound-links-errors.md#what-changes-for-other-callers)
page: four answers tighten, none widens.

## Open, outside this amendment

- `mkdir_all` makes missing directories above the root of its caller,
  as today; no link is involved. A later record closes it.

Sender 0 acting for a rooted pid, held by decision 3 only for the
requests it names, is held on every request since [sender 0](0006-clang-lld-image-bound-root-sender-zero.md).

Hard links, which the store does not keep, are refused by rule in the C
library, in the order of Linux: [hard links](0006-clang-lld-image-bound-links-hard.md).

## Terms

- **root**: the normalized path the kernel answers for the caller of a
  request: the sender, or for the client of the kernel (sender 0) the pid
  it names ([`caller_root.rs:44`](../userland/capsule_vfs/src/server/fs_gate/caller_root.rs#L44 "caller_root")).
- **tool tree**: an entry of `TOOL_TREES`, a child of `/tmp` with no owner,
  where the runs of one tool live; a run is `<tree>/<boot>.<n>`.
- **at or below** and **strictly below**: by whole components, as
  `inside` reads them ([`rooted.rs:40`](../userland/capsule_vfs/src/server/fs_gate/rooted.rs#L40 "inside")).
- **maker**: the pid that made a link, `owner` in the store.
- **stamp**: the root a link records, of the request that made it.
