# ADR 0006, root rule 1 amended: sender 0 held on every request

Part of the [root](0006-clang-lld-image-bound-root.md) page of ADR 0006:
an amendment of its rule 1, built with its tests and planted reverts,
after a review that accepted its design.

## The gap

Sender 0 is the client of the kernel: a message with no `proc.` stamp.
For it vfs reads the pid the request names as its caller. Rule 1 held
sender 0 to the root of that pid in the tool trees, and the
[links](0006-clang-lld-image-bound-links.md) amendment held it for the
two link ops and for a request that met a link. Any other request by
sender 0 for a rooted pid was served outside that root. The same request
sent by the pid itself was refused EACCES. So the kernel acting for a
pid was granted what the pid is not. No page asked for that, and the
links index left it open.

## The rule

A request from sender 0 naming pid `P` gets, at the rooted gate, the
answer `P` gets when it sends the request itself:

| Root of `P` | Rooted gate |
|---|---|
| `Rooted(R)` | `within`: an op a rooted caller may make, every path inside `R`; else EACCES |
| `Unrooted` | served, as before |
| `Unknown` | EACCES |
| `Kernel`, pid 0 for itself or a payload too short for a pid | served, but for the two link ops |

Where the gate holds it:
- `held_by`
  ([`caller_root.rs:68`](../userland/capsule_vfs/src/server/fs_gate/caller_root.rs#L68 "held_by"))
  has no shortcut for sender 0. The `Rooted` arm
  ([`caller_root.rs:79`](../userland/capsule_vfs/src/server/fs_gate/caller_root.rs#L79 "within"))
  applies to every sender.
- admit asks the gates once as sent, before any link is looked up
  ([`admit.rs:43`](../userland/capsule_vfs/src/server/admit.rs#L43 "refused(req)")),
  and then at each hop and as landed.
- The second ask, and the walk mark `met` it read, are gone. Sender 0 was
  the only sender they changed the root answer for. The second ask also
  asked the kernel for the caps of the sender, and the registry for an
  owner, again within the one request; a cap withdrawn between two asks
  of one request was never held to, so one ask suffices.

Answers that change, all for sender 0 alone:

| Case | Before | Now |
|---|---|---|
| a pid at `R`, a path outside `R` and the tool trees, no link met | served | EACCES |
| a pid at `R`, a path in a tool tree outside `R`, link or none | ENOENT | EACCES |
| a pid at `R`, an op a rooted caller may not make | served | EACCES |
| an `Unknown` pid, a request that meets no link | served | EACCES |
| a pid at `R`, a walk errno (ELOOP, EEXIST, ENAMETOOLONG) for a path outside `R` | that errno | EACCES, the walk not entered |

No answer changes for a sender other than 0, and none inside `R`, for an
unrooted pid or for pid 0 itself. Sender 0 still skips the FileSystem
check of its pid, as the kernel client rule of fs_gate.rs states.

## Who sends as sender 0

- The kernel stamps `proc.<pid>` on the messages it routes
  ([`kernel_ipc.rs:49`](../src/ipc/kernel_ipc.rs#L49 "proc.")).
- A receiver reads an unstamped sender as 0
  ([`sender_pid.rs:25`](../src/syscall/microkernel/ipc/sender_pid.rs#L25 "strip_prefix")).
- gone_notice sends only to device holders, and vfs holds no device.
- No kernel code builds a vfs request, so no caller on main changes. The
  rule closes the gap for any later kernel client.

## The split

The four gates now live in a pure
[`refuse.rs:41`](../userland/capsule_vfs/src/server/fs_gate/refuse.rs#L41 "refusal").
It works over
[`Asks`](../userland/capsule_vfs/src/server/fs_gate/refuse.rs#L35 "pub trait Asks"),
and the kernel and registry calls sit in
[`live.rs:25`](../userland/capsule_vfs/src/server/fs_gate/live.rs#L25 "pub struct Live").
This lets the host proofs mount
[`gates.rs:31`](../userland/capsule_vfs/src/server/gates.rs#L31 "pub fn refused")
as vfs ships it
([`vfs_gates_wire.rs:27`](../userland/fs_proofs/src/vfs_gates_wire.rs#L27 "mod gates")).

## Tests

- [`vfs_four_gates_tests.rs:99`](../userland/fs_proofs/src/vfs_four_gates_tests.rs#L99 "a_rooted_pid_gets_its_own_root")
  and
  [`vfs_four_gates_tests.rs:112`](../userland/fs_proofs/src/vfs_four_gates_tests.rs#L112 "every_other_caller")
  run the real gates through admit, with the exact status of each row.
  These answers held before the rule too.
- [`vfs_sender_zero_tests.rs:27`](../userland/fs_proofs/src/vfs_sender_zero_tests.rs#L27 "sender_0_for_a_rooted_pid")
  checks that sender 0 for a rooted pid gets the status of that pid for
  every row, and that each refusal comes before the walk.
- [`vfs_sender_zero_tests.rs:38`](../userland/fs_proofs/src/vfs_sender_zero_tests.rs#L38 "before_any_link_is_looked_up")
  checks that a link outside the root is never looked up.
- [`vfs_sender_zero_tests.rs:47`](../userland/fs_proofs/src/vfs_sender_zero_tests.rs#L47 "for_an_unknown_root")
  covers an `Unknown` pid and an unrooted one.
- [`vfs_gates_order_tests.rs:61`](../userland/fs_proofs/src/vfs_gates_order_tests.rs#L61 "the_owned_and_read_only_gates")
  runs the owned gate and the read only gate after the rooted gate.
- [`vfs_rooted_link_kernel_tests.rs:31`](../userland/fs_proofs/src/vfs_rooted_link_kernel_tests.rs#L31 "another_run_is_eacces")
  now expects EACCES for another run, link or none, with the walk not
  asked.

Planted reverts, each run once and each caught:
- the shortcut put back;
- the shortcut for `Unknown` alone;
- `Kernel` refused;
- `within` asking the first path only;
- the tool gate asked before the rooted gate;
- `caller_of` reading the payload pid for every sender;
- the as-sent ask dropped;
- the FileSystem check dropped;
- the owned gate dropped, and the read only gate dropped.

## Limits

No booted test: no kernel path on main sends sender 0 to vfs, so a boot
would show nothing. The proofs run the gates that ship.
