# ADR 0006, links use: who follows, reads and moves a link

Part of the [links](0006-clang-lld-image-bound-links.md) amendment of
ADR 0006. Accepted with conditions, each met on these pages; the store of L1, the walk of L2 and the gate of L3 built ([L1](0006-clang-lld-image-bound-links-built-l1.md), [L2](0006-clang-lld-image-bound-links-built-l2.md), [L3](0006-clang-lld-image-bound-links-built-l3.md)), the rest not built.

## The stamp, and who may use a link

Each link records `stamp`: `Rooted(R)` of the request that made it, or
none for an unrooted maker. To use a link is to follow it, read its text,
rename it, or rename a directory that holds it.

- **A stamped link, stamp `S`.** Used only by a caller with `Rooted(F)`
  where `F` equals `S` exactly: the maker, or a process held to the very
  same root. A caller whose root holds `S` but is not `S`, the tool for a
  link of its child, uses it not; nor does an unrooted caller. EACCES.
- **An unstamped link.** Only its maker, and only while `Unrooted`, as
  before ([`stamp.rs:67`](../userland/capsule_vfs/src/store/fdtable/rooted/stamp.rs#L67 "owner == caller"),
  [`link_walk.rs:88`](../userland/capsule_vfs/src/server/link_walk.rs#L88 "refused_use")).
  A rooted caller meeting one, a reused pid among them, is answered EACCES.
- **Looking at a link** with a stat that does not follow is served to a
  user of it, and to a caller whose root holds the stamp, with the type,
  the length of the text, the inode number and the birth time; never the
  text. So the runner of a run sees that an entry of a child is a link and
  removes it ([bounds](0006-clang-lld-image-bound-links-bounds.md#run-end-and-teardown)).
- **Removal** of a link, alone or with its directory, is held to no maker,
  as today: a removal names nothing. Replacing a link by a rename onto it
  is a use, EACCES to a caller that may not use it.

**Why equality, not a root that holds the stamp.** A text handed out
leaves the server: the C library and the Rust standard library join it to
the path they asked with and fold `..` by text, and `realpath` and
`canonicalize` send one readlink a component. A link of a child, read by
the tool, could then fold out of the root of the child into `<run>/tool/`
with no link met in the server; a chain of a child link and a tool link
would do it one readlink at a time. Under equality every text and every
link a caller meets was made under its own root: whatever its runtime
folds lands where the rooted gate holds that same root, and any link of
another root on the way, of a child or of the parent, is EACCES. The tool
may set a link down in the root of its child; the child never uses it,
and the tool, its maker, reads it under its own root. So a path a child
hands the tool, `C/src/x`, may lead the tool through its own link into
`R/tool/src/x`: a tool that checks a path a child gave it by text, as
below `C`, is not checking it; the child gains no access of its own.

**What it gives up.** The tool does not read a link a build script made in
its `OUT_DIR`; the build script copies instead. Cargo, rustc, ld.lld and
zig make their links in the tool process, under the root of the run, and
use them there. The go tool makes none (units page).

## How a link is followed

The walk follows links in the server
([`link_follow.rs:46`](../userland/capsule_vfs/src/server/link_follow.rs#L46 "follow")).
Kept: the gate asked of each link path before it is read, and the request
rebuilt over where it lands and given to the four gates again
([`admit.rs:51`](../userland/capsule_vfs/src/server/admit.rs#L51 "refused")).
Added: `link` gives the stamp with the target and the maker; the rule of
use is asked of every link the walk meets, in place of the bare maker
test, and of the last link of a readlink; a stamped link is read by `fold_within(S, parent, target)` in place of `fold`, a
reading that leaves `S` EACCES. An unstamped link is read by `fold` as
today. Changed for every caller: one hop counter of 40 for the whole
request, where `link_walk.rs` sets 40 for each path
([`link_walk.rs:56`](../userland/capsule_vfs/src/server/link_walk.rs#L56 "MAX_HOPS")),
ELOOP past it; and the 255-byte length checked after each hop, not only
at the end, ENAMETOOLONG.

Two checks stand apart. `fold_within` keeps the landing at or below the
stamp, which is the root of the caller; the second gate asks `within` of the landing
path against the root of the caller, for sender 0 too, since `CallerRoot`
holds it to the root of the pid it names. A fault in one is refused by
the other.

**No window.** vfs serves one request at a time: it receives, dispatches
over the one store and replies before the next receive
([`runner.rs:46`](../userland/capsule_vfs/src/server/runner.rs#L46 "loop"),
[`userland/capsule_vfs/src/server/runner.rs:60`](../userland/capsule_vfs/src/server/runner.rs#L60 "dispatch")).
The gates, the walk, the second gate and the handler run inside that one
dispatch over a store no other client changes. The one text a client is
handed, by readlink, is a text made under its own root, so what the client
folds from it is held by the gate to that root at its next request. No
link is swapped between check and use.

**Cost.** L1 keeps the links in a map by name, so each component of a
walk is one lookup, not a scan of up to 1536 links. With the length
checked at each hop, no path in a walk passes 255 bytes, so a request
costs at most 40 hops of at most 128 components each.

## Moves

A relative target is read from where its link stands, so a move changes
where it leads: `R/a/b/l` naming `../../x` reads `R/x`, and moved to `R/l`
it would read above `R`. A rename that moves a link, alone or in a
directory, asks before anything moves
([`rename.rs:41`](../userland/capsule_vfs/src/store/fdtable/rename.rs#L41 "links_may_move")),
for each moved link with stamp `S`, the rule of use for the caller,
`rooted_place(S, new)` and `fold_within(S, new parent, target)`, and for
an unstamped one `link_place` and the maker, as before roots
([`moves.rs:40`](../userland/capsule_vfs/src/store/fdtable/rooted/moves.rs#L40 "links_may_move")).
Every moved link name, stamped or not, is at most 255 bytes, held there
before `move_names` builds the new names
([`moves.rs:49`](../userland/capsule_vfs/src/store/fdtable/rooted/moves.rs#L49 "MAX_NAME")).
One failure refuses the whole rename and moves nothing: EACCES for the
rule of use, EPERM for place or reading, ENAMETOOLONG for length. A copy
that holds a link is refused as today
([`copy.rs:34`](../userland/capsule_vfs/src/store/fdtable/copy.rs#L34 "links_at_or_below")).
