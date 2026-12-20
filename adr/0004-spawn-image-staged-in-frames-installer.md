# ADR 0004: the installer as a deputy

Part of [ADR 0004](0004-spawn-image-staged-in-frames.md), status accepted
with conditions after the third security review. It answers
N1 of the [third review](0004-spawn-image-staged-in-frames-review-3.md).

Since these pages were written, the pending-reply code they read was rewritten around
the `served` token of each queue ([`served.rs:30`](../src/syscall/microkernel/ipc/pending_reply/served.rs#L30 "dequeued")):
`last_served`, `record_served`, `SERVED_SLOTS` and `resolve_on_behalf_of`
are gone, and a cite to them names the file and line as reviewed, with no
link.

## Parts

- [What any program can make the installer do today, and the rule](0004-spawn-image-staged-in-frames-installer-rule.md)
- [How long a launcher waits, what a toolchain meets in the first release, and the tests](0004-spawn-image-staged-in-frames-installer-tests.md)
