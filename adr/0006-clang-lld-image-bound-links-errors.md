# ADR 0006, links errors: the errno of every refusal

Part of the [links](0006-clang-lld-image-bound-links.md) amendment of
ADR 0006. Accepted with conditions, each met on these pages; the store of L1, the walk of L2 and the gate of L3 built ([L1](0006-clang-lld-image-bound-links-built-l1.md), [L2](0006-clang-lld-image-bound-links-built-l2.md), [L3](0006-clang-lld-image-bound-links-built-l3.md)), the rest not built. Rows marked "as today" keep the answer of
main for every caller.

## Making and reading

| Case | Errno | Who answers |
|---|---|---|
| any request whose caller root is `Unknown`, sender 0 included, a link op or the removal of a link included | EACCES | the rooted gate, the walk |
| a link op, a use of a link, or a no-follow stat of one, by pid 0 acting for itself (`Kernel`); its removal of a link is served | EACCES | the rooted gate, the walk |
| a link op by a rooted caller, or by sender 0 for one, naming a path outside its root, a tool tree included; any request by sender 0 for a rooted pid naming, as sent or as landed, a path outside its root, a tool tree included, link or none ([sender 0](0006-clang-lld-image-bound-root-sender-zero.md)) | EACCES | the rooted gate |
| a caller rooted above a tool tree, or sender 0 for one, naming a path in the tree (as for a caller not rooted in that run, below); a copy, rmdir or rename of a path that holds a tool tree, by a caller the rooted gate passes | ENOENT | the tool gate, before the walk looks up any link |
| a link path that does not normalize, for a rooted caller | EACCES | the rooted gate, as for every op |
| a path in a tool tree by a caller not rooted in that run, the rooted gate having passed it | ENOENT | the tool gate, as today |
| a link at the root itself, a root outside `/tmp`, a place in a hidden tree that does not hold the root | EPERM | the store, `rooted_place` |
| a place that holds a hidden tree below it, stamped or not | EPERM | the store |
| an unrooted link outside `link_place` | EPERM | the store, as today |
| a target empty, over 255 bytes, holding NUL, not UTF-8 | EINVAL | the handler and the store, as today |
| a target whose reading rises above the root at any step, enters a hidden tree of another, or is absolute and does not begin with the root byte for byte | EPERM | the store, `fold_within` |
| a name already taken | EEXIST | the store, as today |
| a parent missing or not a directory | ENOENT, ENOTDIR | the store, as today |
| the run at 128, a stamp outside the trees at 32, the outside stamps at 128, an unrooted maker at 128, the unrooted pool at 1024: no sweep | ENOSPC | the store |
| the rooted pool full after the sweep, or full within `REAP_GAP_MS` of the last sweep | ENOSPC | the store |
| a readlink of a file or directory; of nothing | EINVAL; ENOENT | the store, as today |
| a readlink whose last link has a stamp that is not the root of the caller, the tool for a link of its child included | EACCES | the walk and the store |

## Following, looking and moving

| Case | Errno | Who answers |
|---|---|---|
| a follow of a link the caller may not use: a stamp that is not its root, an unstamped link met by a rooted caller, another maker of unstamped link | EACCES | the walk |
| a no-follow stat of a link whose stamp neither is nor lies below the root of the caller, or of an unstamped link of another maker | EACCES | the walk |
| a stamped reading that leaves its stamp | EACCES | the walk |
| a landing path outside the root of the caller | EACCES | the second gate |
| more than 40 hops in the whole request; a path over 255 bytes after any hop | ELOOP; ENAMETOOLONG | the walk, tighter for every caller |
| a settimes that asks no follow at a link the caller may not use (another maker, a root that only holds the stamp, the kernel for itself, a root it cannot answer) | EACCES | the walk, and the store again |
| an open that asks no follow at a link; a mkdir there; an exclusive create there | ELOOP; EEXIST; EEXIST | the walk, as today ([`link_rules.rs:41`](../userland/capsule_vfs/src/server/link_rules.rs#L41 "refuse_at_link")) |
| a rename that moves a link the caller may not use, or replaces one by renaming onto it | EACCES | the walk and the store |
| a rename that moves a stamped link out of its place or reading | EPERM | the store |
| a rename that would make a link name over 255 bytes | ENAMETOOLONG | the store, new for every caller |
| a rename of a link onto a directory | EISDIR | the store, as today |
| an rmdir at a link | ENOTDIR | the store, as today |
| a copy of a link or of a tree that holds one | EPERM | the store, as today |
| a copy onto a link | EEXIST | the store, as today |

## What changes for other callers

Nothing widens. Four answers tighten for every caller: a listing no
longer shows a link in a hidden tree to a walk that starts outside it; a
rename that would make a link name over 255 bytes is ENAMETOOLONG, file
names keeping the rule of today; a request counts 40 hops in all, not 40
for each of its paths; and a path that grows past 255 bytes at a hop is
refused at that hop. A fifth, no place that holds a hidden tree, changes
no answer on main. An unrooted caller meets a stamped link only in a root
outside the tool trees, and is answered EACCES for every use of it; it
may still remove it. Sender 0 acting for a rooted pid lost the unrooted
rule here for the two link ops and every request that meets a link, and
for every other request by [sender 0](0006-clang-lld-image-bound-root-sender-zero.md). Pid 0 acting for itself (`Kernel`) no longer makes, follows,
reads or looks at a link; it may still remove one.
