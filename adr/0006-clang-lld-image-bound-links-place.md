# ADR 0006, links place: where a rooted link stands and what it names

Part of the [links](0006-clang-lld-image-bound-links.md) amendment of
ADR 0006. Accepted with conditions, each met on these pages; not built.

## The root of a request

Every rule here is asked of one answer, `CallerRoot`, resolved once for a
request: the caller is the sender, or for the client of the kernel
(sender 0) the pid it names
([`reach.rs:88`](../userland/capsule_vfs/src/server/fs_gate/reach.rs#L88 "caller_of")),
and the kernel answers its root by MkFileRoot. Four values: `Unrooted`;
`Rooted(R)`; `Kernel` for pid 0 acting for itself; and `Unknown` when the
kernel cannot answer, the pid has no live process, or the root is not
text. `caller_root` today folds `Unknown` into None, the answer for an
unrooted caller
([`root_ask.rs:66`](../userland/capsule_vfs/src/server/fs_gate/root_ask.rs#L66 "caller_root"));
the requests below never take that fold. `CallerRoot` covers
`OP_SYMLINK`, `OP_READLINK`, and every request that meets a link: one on
the way of any path it names, at the last component of one, or at or
below the path of a removal, either path of a rename, or either path of
a copy:

- `Unknown` is refused EACCES, sender 0 included;
- `Kernel` makes no link and uses none, EACCES; a removal of a link, or
  of a tree that holds one, is served to `Kernel`, as removal names
  nothing, and refused to `Unknown`;
- `Rooted(R)` holds every path of the request to `within`, as sent and as
  landed, the second path of a rename too, for sender 0 as for any
  sender, though `held` passes sender 0 today
  ([`root_ask.rs:39`](../userland/capsule_vfs/src/server/fs_gate/root_ask.rs#L39 "held"));
- the same answer reaches the rooted gate, the tool gate, the walk and the
  handler, the mkdir handler included, which asks again today
  ([`dispatch.rs:62`](../userland/capsule_vfs/src/server/dispatch.rs#L62 "caller_root")),
  and the kernel is not asked twice for one request.

## Where a link may stand

For `Rooted(R)`, a link path `P`, normalized and with the links on its way
already followed by the walk, may take a link when all of these hold:

1. **The gate.** `rooted_op` admits `OP_SYMLINK` and `OP_READLINK`, and
   `paths_named` counts one path for each, the link path
   ([`rooted_ops.rs:55`](../userland/capsule_vfs/src/server/fs_gate/rooted_ops.rs#L55 "paths_named")),
   so `within` asks the root of it
   ([`rooted.rs:53`](../userland/capsule_vfs/src/server/fs_gate/rooted.rs#L53 "within")).
   The target text is not a path the gate reads; rule 5 holds it.
2. **Strictly below `R`.** `P` is not `R`: the root stays a directory.
3. **Strictly below `/tmp/`.** As for an unrooted link; a caller whose
   root is outside `/tmp` makes no link.
4. **No tree of another.** For each tree `T` that `hidden` names, the
   guarded, owned and tool trees
   ([`lookup.rs:42`](../userland/capsule_vfs/src/store/owned/lookup.rs#L42 "hidden")),
   `P` in `T` only when `R` is at or below `T`; and `P` never holds a
   hidden tree below it. A root that holds the tool trees, `/tmp` or `/`
   for a local build, makes no link in a run, nor at `/tmp/tc` once the
   ADR 0024 trees stand below it.
5. **The target reads inside `R`**, below.

`make_link(path, target, owner, root)` takes the root with no default. For
`Unrooted` it keeps `link_place` byte for byte
([`links.rs:46`](../userland/capsule_vfs/src/store/fdtable/links.rs#L46 "link_place"));
for `Rooted(R)` it asks `rooted_place(R, P)`, rules 2 to 4. The second
clause of rule 4, no place that holds a hidden tree, binds an unstamped
link too, on make and on move; on main no place `link_place` admits holds
one, since each tool tree is a child of `/tmp`, so no answer of today
changes.

## How a target is read

`fold_within(R, base, text)` reads a target text against the directory
`base` the link stands in, which is at or below `R`:

- **The start.** A relative text starts at `base`. An absolute text (`/`
  first) must begin with `R` byte for byte, followed by `/` or its end,
  and starts at `R` with the rest; any other absolute text is refused, so
  `//tmp/...` and `/tmp/./...` spellings of `R` are refused. For `R` =
  `/` every absolute text starts at `/`; rule 4 still holds it.
- **Each component.** An empty one and `.` are dropped; a name is pushed;
  `..` pops one, and is refused when the path so far is `R` itself. So the
  reading never rises above `R`, not even for one step that a later name
  would bring back: from `R/l`, `../<w>.<n>/x` is refused though it ends
  at `R/x`. No step enters a tree of rule 4 that does not hold `R`.
- **The end** is at or below `R` by construction, and is checked once more.
- **The text** is UTF-8, 1 to 255 bytes, with no NUL, as today.

Refusal is EPERM. Nothing is clamped: `fold` clamps at `/`
([`link_follow.rs:76`](../userland/capsule_vfs/src/server/link_follow.rs#L76 "fold")),
and a reading clamped at `R` would turn `../../etc` into `R/etc`, a path
the maker did not name. An absolute text is never read against `R`: a
rooted process names `R/x` as `R/x`, as in every other request, and `/x`
is refused, not taken as `R/x`. The text is stored as written, so readlink
answers what was given. A target may name a path that does not exist; it
is read again at every follow.

A target never names the own toolchain under `/toolchains/B`, though the
run may read it there through the rooted gate of ADR 0024: that path is
outside `R`. A tool passes its sysroot by path, as `--sysroot=/toolchains/B`.

## The tool trees

A tool tree is `/tmp/cc`, `/tmp/rustc` or `/tmp/go`
([`tool_trees.rs:26`](../userland/capsule_vfs/src/store/owned/tool_trees.rs#L26 "TOOL_TREES")),
and later each `/tmp/tc/P` of the ADR 0024 table; the rules key on the
root and on `hidden`, and rule 4 refuses a place above a tree, so a tree
added later needs no change here. A run
reaches its root alone. Inside the tree of the own run a link may stand
only inside the own root, `<run>/tool/` included, which only the tool
reaches. The tree itself and every other run are outside the root: the
rooted gate answers EACCES, the tool gate ENOENT to any caller rooted
elsewhere
([`tool_tree.rs:64`](../userland/capsule_vfs/src/server/fs_gate/tool_tree.rs#L64 "tool_reaches")).
A link at the tree would stand above every run, so none is allowed. An
unrooted caller still makes no link in a tool tree.

## Listings

A listing walks the links with no filter today
([`query.rs:85`](../userland/capsule_vfs/src/store/fdtable/query.rs#L85 "links"),
[`children.rs:69`](../userland/capsule_vfs/src/store/fdtable/children.rs#L69 "links")),
harmless while no link stands in a hidden tree. `shown_links(within)`
applies the rule of `shown` to links: a link in a hidden tree is listed
only by a walk that starts inside that tree. A listing of `/tmp` or `/`
shows no name below a tool tree, so no run, boot word or name a child
chose leaves the run that way.
