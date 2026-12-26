# ADR 0006, plan: the listing of a tool tree, by whole component

Part of the [plan](0006-clang-lld-image-bound-plan.md) of ADR 0006. Unit
6, trust path, with the [tree](0006-clang-lld-image-bound-plan-tree.md)
and [tree tests](0006-clang-lld-image-bound-plan-tree-tests.md) pages:
a finding of the security review of the unit, its fix, and the tests and
reverts of the fix. Built is not booted: every answer below is a host test.

## The finding

A listing leaked the names of a sibling root that shares a text prefix.
The list handler passed the prefix to the store as it came, and the store
kept every name that began with it, with no component boundary. A caller
the kernel roots at `/tmp/cc/<boot>.1` passes the tool gate for a listing
of its own root, `/tmp/cc/<boot>.1` with no trailing slash, and the store
answered the names of `/tmp/cc/<boot>.10/` too: another run. A child of a
run rooted at `<A>/w1` saw the names of `<A>/w10/` the same way. The gate
was right; the listing answered more than the directory it was asked for.

## The fix

- The list handler normalizes its prefix as every other handler reads a
  path, and one that does not normalize, a climb through `..`, is EINVAL,
  as they answer it
  ([`list.rs:65`](../userland/capsule_vfs/src/server/handlers/list.rs#L65 "normalize(prefix)")).
- The store keeps a name only when it lies below the directory the prefix
  names, by whole component
  ([`userland/capsule_vfs/src/store/fdtable/query.rs:59`](../userland/capsule_vfs/src/store/fdtable/query.rs#L59 "in_subtree")),
  through the test dirstat already made
  ([`in_subtree`](../userland/capsule_vfs/src/store/fdtable/dirstat.rs#L23 "in_subtree")),
  which now reads a trailing slash as the same directory. `/pkg/` shows in
  a listing of a directory it is below, by the same test
  ([`query.rs:95`](../userland/capsule_vfs/src/store/fdtable/query.rs#L95 "in_subtree")).

## Behaviour outside the trees

A listing names a directory, as a directory listing does on Linux. Two
answers change, for every caller:

- a prefix that only begins a name, `/do` for `/docs`, or `/tm` for
  `/tmp`, lists nothing, where it listed every name it began;
- a prefix with no trailing slash no longer lists the directory itself,
  as one with the slash never did; every client already left that entry
  out (`dir.rs` of nonos-std, `dir_children.rs` of capsule_linux).

Every other caller of the list op sends a directory, with or without the
trailing slash, and its answer is unchanged. Tab completion of the
terminal sent the partial word; it now lists the directory that holds the
word and keeps the names the word begins
([`userland/capsule_terminal/src/event/on_tab.rs:53`](../userland/capsule_terminal/src/event/on_tab.rs#L53 "let dir")),
the candidates it had before, within the cap of one listing. No test asserted the old answers.
The C library still narrowed a full listing as a string prefix, which on a
directory climbed to `<dir>/..`, refused a rooted run: the
[tree children](0006-clang-lld-image-bound-plan-tree-children.md) page.

## Files

- vfs: `server/handlers/list.rs`, `store/fdtable/query.rs` and
  `dirstat.rs`; the README of capsule_vfs.
- Terminal: `event/on_tab.rs` of capsule_terminal.
- Proofs: `vfs_list_tree_tests.rs` (new) of `fs_proofs`, mounted by
  `vfs_handlers.rs` beside the list handler it drives.

## Tests

`vfs_list_tree_tests.rs`, four tests, through the shipping list handler:

- a run named `.1` beside a run named `.10`: the gate serves the `.1`
  caller a listing of its own root, and that listing, with or without the
  trailing slash, holds its own names and no name of `.10`;
- a child `w1` beside a child `w10`: the listing of `w1` is its one file;
- outside the trees, `/docs` beside `/docs2`: `/docs`, `/docs/`, `docs`
  and `/./docs//` list `/docs/a` alone, `/do` lists nothing,
  `/docs/../docs2` is EINVAL, and `/` lists both directories;
- [`tool_served`](../userland/capsule_vfs/src/server/fs_gate/tool_tree.rs#L39 "tool_served")
  called with sender 0 refuses a path through `..` into a tree,
  `/tmp/x/../cc/y`, and one whose climb lands inside the root of the pid
  it names, while that root named plainly is served (finding 2 of the
  review: the refusal at
  [`tool_tree.rs:76`](../userland/capsule_vfs/src/server/fs_gate/tool_tree.rs#L76 "return false")
  had no test).

## Reverts caught

Each was planted, the tests of `fs_proofs` run, and the tree restored:

- the store match back to a plain `starts_with` of the prefix: three
  tests fail, `.1` and `.10`, `w1` and `w10`, and `/docs` and `/docs2`;
- the list handler without the normalize, the prefix passed as it came:
  two tests fail, `.1` and `.10` (`<A>//.`) and `/docs` and `/docs2`;
- the refusal of a path that does not normalize turned into a `continue`
  in `tool_reaches`: the sender 0 test fails.
